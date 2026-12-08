package main

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"math"
	"strconv"
	"strings"
)

// namedFloatNewtype reports whether typ is a type the package defines over
// a float, "type Celsius float64", and the Rust float it holds.
func namedFloatNewtype(typ types.Type) (*types.Named, string, bool) {
	if !anyFormatTypeIsLocalNamedBasic(typ) {
		return nil, "", false
	}
	named, ok := types.Unalias(typ).(*types.Named)
	if !ok {
		return nil, "", false
	}
	basic, ok := named.Underlying().(*types.Basic)
	if !ok || basic.Info()&types.IsFloat == 0 {
		return nil, "", false
	}
	if basic.Kind() == types.Float32 {
		return named, "f32", true
	}
	return named, "f64", true
}

// writeRustFloatLiteral writes a constant as a Rust float literal, the
// value Go gives it when it becomes a float64.
func writeRustFloatLiteral(out *strings.Builder, value constant.Value) bool {
	f, _ := constant.Float64Val(constant.ToFloat(value))
	if math.IsInf(f, 0) || math.IsNaN(f) {
		return false
	}
	text := strconv.FormatFloat(f, 'g', -1, 64)
	if !strings.ContainsAny(text, ".eE") {
		text += ".0"
	}
	if f < 0 {
		out.WriteString("(")
		out.WriteString(text)
		out.WriteString(")")
		return true
	}
	out.WriteString(text)
	return true
}

// writeNamedFloatPrimitiveExpression writes an expression of a named float
// type as the float it holds, so `c*9/5 + 32` with c a Celsius is f64
// arithmetic on the value inside c.
func writeNamedFloatPrimitiveExpression(out *strings.Builder, expr ast.Expr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || expr == nil {
		return false
	}
	_, rustType, ok := namedFloatNewtype(typeInfo.GetType(expr))
	if !ok {
		return false
	}
	if value, ok := constExpressionValue(expr); ok && isConstantExpression(expr) {
		return writeRustFloatLiteral(out, value)
	}
	switch e := expr.(type) {
	case *ast.ParenExpr:
		var inner strings.Builder
		if !writeNamedFloatPrimitiveExpression(&inner, e.X) {
			return false
		}
		out.WriteString("(")
		out.WriteString(inner.String())
		out.WriteString(")")
		return true
	case *ast.BinaryExpr:
		switch e.Op {
		case token.ADD, token.SUB, token.MUL, token.QUO:
		default:
			return false
		}
		var left, right strings.Builder
		if !writeNamedFloatPrimitiveOperand(&left, e.X) || !writeNamedFloatPrimitiveOperand(&right, e.Y) {
			return false
		}
		out.WriteString("(")
		out.WriteString(left.String())
		out.WriteString(" ")
		out.WriteString(e.Op.String())
		out.WriteString(" ")
		out.WriteString(right.String())
		out.WriteString(")")
		return true
	case *ast.UnaryExpr:
		if e.Op != token.SUB && e.Op != token.ADD {
			return false
		}
		var operand strings.Builder
		if !writeNamedFloatPrimitiveOperand(&operand, e.X) {
			return false
		}
		if e.Op == token.SUB {
			out.WriteString("-")
		}
		out.WriteString(operand.String())
		return true
	case *ast.CallExpr:
		if len(e.Args) == 1 && typeInfo.IsTypeConversion(e) {
			out.WriteString("(")
			arg := e.Args[0]
			if numericConversionCastNeedsParens(arg) {
				out.WriteString("(")
				writeNumericConversionValueForRustType(out, arg, rustType)
				out.WriteString(")")
			} else {
				writeNumericConversionValueForRustType(out, arg, rustType)
			}
			out.WriteString(" as ")
			out.WriteString(rustType)
			out.WriteString(")")
			return true
		}
	}
	if ident, ok := expr.(*ast.Ident); ok && isCurrentReceiverIdent(ident) && currentReceiverScalarTypeDefinition() {
		TranspileExpression(out, expr)
		return true
	}
	var value strings.Builder
	if ident, ok := expr.(*ast.Ident); ok && isVarBare(ident.Name) {
		value.WriteString(rustIdentForUseWithCapture(ident))
	} else if isExpressionResultBare(expr) {
		TranspileExpression(&value, expr)
	} else if typeInfo.ReturnsWrappedValue(expr) {
		value.WriteString("(*")
		TranspileExpressionContext(&value, expr, LValue)
		WriteBorrowMethod(&value, false)
		value.WriteString(".as_ref().unwrap())")
	} else {
		TranspileExpression(&value, expr)
	}
	// Behind a Mutex the guard is dropped at once: `(a-b)*(a+b)` reads the
	// value a holds twice in one statement.
	if NeedsConcurrentWrapper() {
		out.WriteString("{ let __named_float = *")
		out.WriteString(value.String())
		out.WriteString(".0")
		WriteBorrowMethod(out, false)
		out.WriteString(".as_ref().unwrap(); __named_float }")
		return true
	}
	out.WriteString("(*")
	out.WriteString(value.String())
	out.WriteString(".0")
	WriteBorrowMethod(out, false)
	out.WriteString(".as_ref().unwrap())")
	return true
}

func writeNamedFloatPrimitiveOperand(out *strings.Builder, expr ast.Expr) bool {
	if value, ok := constExpressionValue(expr); ok && isConstantExpression(expr) {
		return writeRustFloatLiteral(out, value)
	}
	// An operand that is the method's receiver is read under its cell's
	// lock: behind a Mutex the guard is dropped at once, so s*s reads the
	// value twice in one statement without locking the cell it already
	// holds.
	if ident, ok := unwrapParens(expr).(*ast.Ident); ok && NeedsConcurrentWrapper() && isCurrentReceiverIdent(ident) && currentReceiverScalarTypeDefinition() {
		var value strings.Builder
		if !writeNamedFloatPrimitiveExpression(&value, expr) {
			return false
		}
		out.WriteString("{ let __named_float = ")
		out.WriteString(value.String())
		out.WriteString("; __named_float }")
		return true
	}
	return writeNamedFloatPrimitiveExpression(out, expr)
}

// writeNamedFloatArithmeticValue writes arithmetic on a named float as a new
// value of that type. The newtype's operator impls take their operands by
// value, and an operand read from a variable is behind a borrow.
func writeNamedFloatArithmeticValue(out *strings.Builder, expr ast.Expr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	typ := typeInfo.GetType(expr)
	var named *types.Named
	var primitive strings.Builder
	if floatNamed, _, ok := namedFloatNewtype(typ); ok {
		if !writeNamedFloatPrimitiveExpression(&primitive, expr) {
			return false
		}
		named = floatNamed
	} else {
		return false
	}
	out.WriteString(goTypesNamedTypeToRust(named))
	out.WriteString("(")
	WriteWrapperPrefix(out)
	out.WriteString(primitive.String())
	WriteWrapperSuffix(out)
	out.WriteString(")")
	return true
}

// writeNamedScalarConstValue writes a constant of a type the package
// defines over a float, bool or string as a value of that type. The Rust
// constant holds the basic value; `c := Red` with `const Red Color = "red"`
// needs a Color. Named integer constants are converted where they are used.
// expr is the constant's identifier, or the selector naming one of another
// package's constants, `cur := money.USD`, whose Rust constant rustName
// holds the basic value just as a constant of this package's does.
func writeNamedScalarConstValue(out *strings.Builder, expr ast.Expr, rustName string) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	typ := typeInfo.GetType(expr)
	if !anyFormatTypeIsLocalNamedBasic(typ) || isNamedIntegerType(typ) {
		return false
	}
	named, ok := types.Unalias(typ).(*types.Named)
	if !ok {
		return false
	}
	basic, ok := named.Underlying().(*types.Basic)
	if !ok {
		return false
	}
	out.WriteString(goTypesNamedTypeToRust(named))
	out.WriteString("(")
	WriteWrapperPrefix(out)
	out.WriteString(rustName)
	if basic.Info()&types.IsString != 0 {
		out.WriteString(".to_string()")
	}
	WriteWrapperSuffix(out)
	out.WriteString(")")
	return true
}

// writeNamedStringNewtypeInnerValue writes a copy of the String a named
// string value holds, for the string operations Go allows on it: len,
// indexing, slicing and ranging.
func writeNamedStringNewtypeInnerValue(out *strings.Builder, expr ast.Expr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	typ := typeInfo.GetType(expr)
	if !anyFormatTypeIsLocalNamedBasic(typ) {
		return false
	}
	named, ok := types.Unalias(typ).(*types.Named)
	if !ok {
		return false
	}
	if basic, ok := named.Underlying().(*types.Basic); !ok || basic.Kind() != types.String {
		return false
	}
	if isConstantExpression(expr) {
		if ident, ok := expr.(*ast.Ident); ok && isConstIdent(ident) && !isLocalConstantIdent(ident) {
			out.WriteString(rustConstName(ident.Name))
			out.WriteString(".to_string()")
			return true
		}
		var literal strings.Builder
		if !writeConstStringLiteralValue(&literal, expr) {
			return false
		}
		out.WriteString(literal.String())
		out.WriteString(".to_string()")
		return true
	}
	if binary, ok := unwrapParens(expr).(*ast.BinaryExpr); ok && binary.Op == token.ADD {
		return writeNamedStringConcatInnerValue(out, binary)
	}
	writeNamedStringUnderlyingClone(out, expr, named)
	return true
}

// writeNamedStringConcatInnerValue writes the String that n + "!" makes for
// n of a string type the package defines: the Strings its operands hold,
// joined.
func writeNamedStringConcatInnerValue(out *strings.Builder, binary *ast.BinaryExpr) bool {
	var operands []ast.Expr
	var collect func(expr ast.Expr)
	collect = func(expr ast.Expr) {
		if inner, ok := unwrapParens(expr).(*ast.BinaryExpr); ok && inner.Op == token.ADD && !isConstantExpression(inner) {
			collect(inner.X)
			collect(inner.Y)
			return
		}
		operands = append(operands, expr)
	}
	collect(binary)
	values := make([]string, 0, len(operands))
	for _, operand := range operands {
		var value strings.Builder
		if !writeNamedStringNewtypeInnerValue(&value, operand) {
			return false
		}
		// Each operand's read ends before the next one's: a lock taken
		// by a temporary would last until the statement ends, and n + n
		// reads the same cell twice.
		if strings.Contains(value.String(), ".lock()") {
			values = append(values, "{ let __v = "+value.String()+"; __v }")
			continue
		}
		values = append(values, value.String())
	}
	out.WriteString("format!(\"")
	out.WriteString(strings.Repeat("{}", len(values)))
	out.WriteString("\"")
	for _, value := range values {
		out.WriteString(", ")
		out.WriteString(value)
	}
	out.WriteString(")")
	return true
}

// writeNamedStringConcatValue writes n + "!" for n of a string type the
// package defines as a value of that type, as Go types it, so it can be
// stored in a slot of the type or passed where one is expected.
func writeNamedStringConcatValue(out *strings.Builder, binary *ast.BinaryExpr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || binary == nil || binary.Op != token.ADD {
		return false
	}
	typ := typeInfo.GetType(binary)
	if !anyFormatTypeIsLocalNamedBasic(typ) || !isNamedStringNewtype(typ) {
		return false
	}
	named := types.Unalias(typ).(*types.Named)
	var inner strings.Builder
	if !writeNamedStringNewtypeInnerValue(&inner, binary) {
		return false
	}
	out.WriteString(goTypesNamedTypeToRust(named))
	out.WriteString("(")
	WriteWrapperPrefix(out)
	out.WriteString(inner.String())
	WriteWrapperSuffix(out)
	out.WriteString(")")
	return true
}

// writeNamedScalarLiteralValue writes a literal that go/types gave a type
// the package defines over a float or string as a value of that type:
// `label("other")` with `func label(s Status)` passes a Status.
func writeNamedScalarLiteralValue(out *strings.Builder, lit *ast.BasicLit) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || lit == nil {
		return false
	}
	typ := typeInfo.GetType(lit)
	if !anyFormatTypeIsLocalNamedBasic(typ) || isNamedIntegerType(typ) {
		return false
	}
	named, ok := types.Unalias(typ).(*types.Named)
	if !ok {
		return false
	}
	basic, ok := named.Underlying().(*types.Basic)
	if !ok {
		return false
	}
	var value strings.Builder
	switch {
	case basic.Info()&types.IsString != 0 && lit.Kind == token.STRING:
		value.WriteString(RustStringLiteral(lit.Value))
		value.WriteString(".to_string()")
	case basic.Info()&types.IsFloat != 0:
		constValue, ok := constExpressionValue(lit)
		if !ok || !writeRustFloatLiteral(&value, constValue) {
			return false
		}
	default:
		return false
	}
	out.WriteString(goTypesNamedTypeToRust(named))
	out.WriteString("(")
	WriteWrapperPrefix(out)
	out.WriteString(value.String())
	WriteWrapperSuffix(out)
	out.WriteString(")")
	return true
}

// writeNamedBoolConstantValue writes true or false given a defined bool
// type of this package, as writeNamedScalarLiteralValue writes a string or
// float literal given one: the newtype around the value (#386). true and
// false are identifiers, not basic literals, so the literal path missed
// them.
func writeNamedBoolConstantValue(out *strings.Builder, ident *ast.Ident) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil || ident == nil || (ident.Name != "true" && ident.Name != "false") {
		return false
	}
	if obj, ok := typeInfo.info.Uses[ident].(*types.Const); !ok || obj.Parent() != types.Universe {
		return false
	}
	typ := typeInfo.GetType(ident)
	if !anyFormatTypeIsLocalNamedBasic(typ) {
		return false
	}
	named, ok := types.Unalias(typ).(*types.Named)
	if !ok {
		return false
	}
	if basic, ok := named.Underlying().(*types.Basic); !ok || basic.Info()&types.IsBoolean == 0 {
		return false
	}
	out.WriteString(goTypesNamedTypeToRust(named))
	out.WriteString("(")
	WriteWrapperPrefix(out)
	out.WriteString(ident.Name)
	WriteWrapperSuffix(out)
	out.WriteString(")")
	return true
}

// writeNamedBoolConstantForExpected writes a bool constant, true or a
// constant of a bool type, given the defined bool type named of this
// package, in the newtype: a named constant by its name, true, false and
// other constant expressions by their value. Written as an expression the
// constant would carry a newtype of its own (writeNamedBoolConstantValue),
// and the slot wraps it once more.
func writeNamedBoolConstantForExpected(out *strings.Builder, value ast.Expr, named *types.Named) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil || named == nil || !anyFormatTypeIsLocalNamedBasic(named) {
		return false
	}
	if basic, ok := named.Underlying().(*types.Basic); !ok || basic.Info()&types.IsBoolean == 0 {
		return false
	}
	tv, ok := typeInfo.info.Types[value]
	if !ok || tv.Value == nil || tv.Value.Kind() != constant.Bool {
		return false
	}
	// A constant is written by its name, which holds the bare bool; true
	// and false, and a constant expression such as !on, by their value.
	inner := strconv.FormatBool(constant.BoolVal(tv.Value))
	if ident, ok := unwrapParens(value).(*ast.Ident); ok && !isPredeclaredBoolConstant(ident) {
		switch {
		case isLocalConstantIdent(ident):
			inner = RustIdentForUse(ident)
		case isConstIdent(ident):
			inner = rustConstName(ident.Name)
		}
	}
	out.WriteString(goTypesNamedTypeToRust(named))
	out.WriteString("(")
	WriteWrapperPrefix(out)
	out.WriteString(inner)
	WriteWrapperSuffix(out)
	out.WriteString(")")
	return true
}

// writeNamedFloatValueForExpected writes a value for a slot of a named
// float type from a constant or from a float expression of another type.
func writeNamedFloatValueForExpected(out *strings.Builder, value ast.Expr, named *types.Named) bool {
	_, rustType, ok := namedFloatNewtype(named)
	if !ok {
		return false
	}
	var inner strings.Builder
	if constValue, ok := constExpressionValue(value); ok && isConstantExpression(value) {
		if !writeRustFloatLiteral(&inner, constValue) {
			return false
		}
	} else {
		if numericConversionCastNeedsParens(value) {
			inner.WriteString("(")
			writeNumericConversionValueForRustType(&inner, value, rustType)
			inner.WriteString(")")
		} else {
			writeNumericConversionValueForRustType(&inner, value, rustType)
		}
		inner.WriteString(" as ")
		inner.WriteString(rustType)
	}
	out.WriteString(goTypesNamedTypeToRust(named))
	out.WriteString("(")
	WriteWrapperPrefix(out)
	out.WriteString(inner.String())
	WriteWrapperSuffix(out)
	out.WriteString(")")
	return true
}

// writeNamedFloatCompoundAssignUnderlyingValue writes the float a named
// float holds for a compound assignment into a float slot: `*c += by` in a
// method of Celsius updates the f64 the receiver holds.
func writeNamedFloatCompoundAssignUnderlyingValue(out *strings.Builder, expr ast.Expr, expected types.Type) bool {
	basic, ok := types.Unalias(expected).(*types.Basic)
	if !ok || basic.Info()&types.IsFloat == 0 {
		return false
	}
	return writeNamedFloatPrimitiveExpression(out, expr)
}

// writeNamedScalarVarSpecValue writes the initial value of `var c Celsius
// = 21.5` or `var s Status = other`: a value of the declared type, which
// the literal or the variable already is.
func writeNamedScalarVarSpecValue(out *strings.Builder, valueSpec *ast.ValueSpec, i int) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || valueSpec == nil || valueSpec.Type == nil || i >= len(valueSpec.Values) {
		return false
	}
	declared := typeInfo.GetType(valueSpec.Type)
	if !anyFormatTypeIsLocalNamedBasic(declared) || isNamedIntegerType(declared) {
		return false
	}
	named, ok := types.Unalias(declared).(*types.Named)
	if !ok {
		return false
	}
	value := valueSpec.Values[i]
	var inner strings.Builder
	if !writeExpressionForExpectedTypesType(&inner, value, named) {
		return false
	}
	WriteWrapperPrefix(out)
	out.WriteString(inner.String())
	WriteWrapperSuffix(out)
	return true
}

// writeNamedIntegerArithmeticPrintValue writes `d + 1` with d a Weekday, as
// a print operand, as a new Weekday: the newtype's operator impls take their
// operands by value, and d is read through a borrow.
func writeNamedIntegerArithmeticPrintValue(out *strings.Builder, expr ast.Expr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || isConstantExpression(expr) {
		return false
	}
	switch unwrapParens(expr).(type) {
	case *ast.BinaryExpr, *ast.UnaryExpr:
	default:
		return false
	}
	named, ok := types.Unalias(typeInfo.GetType(expr)).(*types.Named)
	if !ok || !isNamedIntegerType(named) || !anyFormatTypeIsLocalNamedBasic(named) {
		return false
	}
	var primitive strings.Builder
	if !writeNamedIntegerPrimitiveExpression(&primitive, expr) {
		return false
	}
	out.WriteString(goTypesNamedTypeToRust(named))
	out.WriteString("(")
	WriteWrapperPrefix(out)
	out.WriteString(primitive.String())
	WriteWrapperSuffix(out)
	out.WriteString(")")
	return true
}
