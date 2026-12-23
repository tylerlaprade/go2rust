package main

import (
	"go/ast"
	"go/token"
	"go/types"
	"strconv"
	"strings"
)

// A pointer method called on a slice element, items[i].Hit(), runs on the
// element itself. It ran on a copy of the element, which shares the
// element's field cells, so a field it set in place reached the element,
// but a map, pointer or slice field it replaced was replaced on the copy
// only:
//
//	func (c *Counter) Hit(tag string) {
//		if c.tags == nil {
//			c.tags = map[string]int{}
//		}
//		c.tags[tag]++
//	}
//	items[1].Hit("a") // items[1].tags stayed nil
//
// The call now takes a copy of the slice's header, which shares the
// slice's backing array, and calls the method on the element in that
// array. It holds no borrow of the slice's cell while the method runs, and
// the copy keeps the array alive if the method appends to the slice, as
// Go's pointer to the element would.
func writeSliceElementMethodCall(out *strings.Builder, sel *ast.SelectorExpr, call *ast.CallExpr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil || !goSliceModeEnabled() {
		return false
	}
	indexExpr, ok := unwrapParens(sel.X).(*ast.IndexExpr)
	if !ok {
		return false
	}
	selection := typeInfo.info.Selections[sel]
	if selection == nil || selection.Kind() != types.MethodVal {
		return false
	}
	fn, ok := selection.Obj().(*types.Func)
	if !ok || fn.Pkg() == nil || isStubBackedStdlibPackagePath(fn.Pkg().Path()) {
		return false
	}
	sig, ok := fn.Type().(*types.Signature)
	if !ok || sig.Recv() == nil {
		return false
	}
	if _, ok := types.Unalias(sig.Recv().Type()).(*types.Pointer); !ok {
		return false
	}
	if !methodCallNeedsMutableReceiver(sel) {
		return false
	}
	elemType := typeInfo.GetType(indexExpr)
	if elemType == nil {
		return false
	}
	named, ok := types.Unalias(elemType).(*types.Named)
	if !ok {
		return false
	}
	switch named.Underlying().(type) {
	case *types.Struct, *types.Basic, *types.Slice, *types.Array, *types.Map:
	default:
		return false
	}
	element, ok := addressableElementOf(indexExpr, 0)
	if !ok {
		return false
	}
	out.WriteString("{ ")
	out.WriteString(element.prelude)
	args := elementMethodCallArguments(sel, call)
	if len(call.Args) > 0 && !argumentsReadNoCells(call.Args) {
		out.WriteString("let __method_args = (")
		out.WriteString(args)
		out.WriteString(",); ")
		args = methodArgumentTupleFields(sig.Params().Len())
	}
	out.WriteString("let __result = ")
	out.WriteString(element.place)
	out.WriteString(".")
	out.WriteString(rustMethodSelectorName(sel))
	out.WriteString("(")
	out.WriteString(args)
	out.WriteString("); __result }")
	return true
}

func elementMethodCallArguments(sel *ast.SelectorExpr, call *ast.CallExpr) string {
	var args strings.Builder
	if !writeMethodCallArguments(&args, sel, call, IsExternalStdlibSelectorMethod(sel), methodCallUsesBareArguments(sel)) {
		for i, arg := range call.Args {
			if i > 0 {
				args.WriteString(", ")
			}
			writeRegularMethodCallArgument(&args, sel, call, arg, i)
		}
	}
	return args.String()
}

func argumentsReadNoCells(args []ast.Expr) bool {
	for _, arg := range args {
		if !isConstantExpression(arg) && !isAddressAtConstantIndex(arg) {
			return false
		}
	}
	return true
}

func isAddressAtConstantIndex(expr ast.Expr) bool {
	address, ok := unwrapParens(expr).(*ast.UnaryExpr)
	if !ok || address.Op != token.AND {
		return false
	}
	element, ok := unwrapParens(address.X).(*ast.IndexExpr)
	if !ok || !isConstantExpression(element.Index) {
		return false
	}
	_, ok = unwrapParens(element.X).(*ast.Ident)
	return ok
}

type addressableElement struct {
	prelude string
	place   string
}

func addressableElementOf(indexExpr *ast.IndexExpr, depth int) (addressableElement, bool) {
	typeInfo := GetTypeInfo()
	suffix := ""
	if depth > 0 {
		suffix = "_" + strconv.Itoa(depth)
	}
	index := "__elem_index" + suffix
	var prelude strings.Builder
	writeIndex := func() {
		prelude.WriteString("let " + index + " = ")
		writeExpressionAsUsize(&prelude, indexExpr.Index)
		prelude.WriteString("; ")
	}
	operand := unwrapParens(indexExpr.X)

	if typeInfo.IsSlice(operand) {
		view := "__elem_view" + suffix
		prelude.WriteString("let __elem_slice" + suffix + " = ")
		writeSliceCellHandle(&prelude, operand)
		prelude.WriteString("; ")
		writeIndex()
		prelude.WriteString("let mut " + view + " = (*__elem_slice" + suffix)
		WriteBorrowMethod(&prelude, false)
		prelude.WriteString(").clone().unwrap_or_default(); ")
		return addressableElement{prelude.String(), view + "[" + index + "]"}, true
	}
	if !typeInfo.IsArray(operand) && !typeInfo.IsPointerToArray(operand) {
		return addressableElement{}, false
	}

	if ident, ok := pointerToArrayInElement(operand); ok {
		pointedArray := "__elem_pointed_array" + suffix
		prelude.WriteString("let mut " + pointedArray + " = ")
		writeArrayElemPtrBorrow(&prelude, ident, true)
		prelude.WriteString("; ")
		writeIndex()
		return addressableElement{prelude.String(), pointedArray + ".as_mut().unwrap()[" + index + "]"}, true
	}

	var arrayCell strings.Builder
	named, _, isNamed := namedArrayTypeForExpr(operand)
	if isNamed && namedArrayNestedInnerDepth(named) > 0 {
		return addressableElement{}, false
	}
	if outer, ok := operand.(*ast.IndexExpr); ok && typeInfo.IsArray(operand) {
		element, ok := addressableElementOf(outer, depth+1)
		if !ok {
			return addressableElement{}, false
		}
		prelude.WriteString(element.prelude)
		if !isNamed {
			writeIndex()
			return addressableElement{prelude.String(), element.place + "[" + index + "]"}, true
		}
		arrayCell.WriteString(element.place + ".0.clone()")
	} else if isNamed {
		writeNamedArrayInnerHandleClone(&arrayCell, operand)
	} else if pointer, ok := pointerToArrayDerefOperand(operand, typeInfo); ok {
		TranspileExpressionContext(&arrayCell, pointer, LValue)
		arrayCell.WriteString(".clone()")
	} else if arrayOperandHasCell(operand) {
		TranspileExpressionContext(&arrayCell, operand, LValue)
		if isPackageVariable(operand) && !NeedsConcurrentWrapper() && !typeInfo.IsPointerToArray(operand) {
			arrayCell.WriteString(".address()")
		} else {
			arrayCell.WriteString(".clone()")
		}
	} else if ident, ok := operand.(*ast.Ident); ok && rangeVariableOwnsItsValue(ident) {
		writeIndex()
		return addressableElement{prelude.String(), RustIdentForUse(ident) + "[" + index + "]"}, true
	} else {
		return addressableElement{}, false
	}

	pointer := "__elem_ptr" + suffix
	prelude.WriteString("let __elem_array" + suffix + " = " + arrayCell.String() + "; ")
	writeIndex()
	prelude.WriteString("let " + pointer + " = { let mut __elem_guard = __elem_array" + suffix)
	WriteBorrowMethod(&prelude, true)
	prelude.WriteString("; std::ptr::addr_of_mut!(__elem_guard.as_mut().unwrap()[" + index + "]) }; ")
	return addressableElement{prelude.String(), "unsafe { &mut *" + pointer + " }"}, true
}

func pointerToArrayInElement(operand ast.Expr) (*ast.Ident, bool) {
	if pointer, ok := pointerToArrayDerefOperand(operand, GetTypeInfo()); ok {
		operand = pointer
	}
	ident, ok := operand.(*ast.Ident)
	return ident, ok && arrayElemPtrIdentPointsToArray(ident)
}

func rangeVariableOwnsItsValue(ident *ast.Ident) bool {
	rustType, ok := rangeLoopVars[ident.Name]
	return ok && !strings.HasPrefix(rustType, "&")
}

func isPackageVariable(x ast.Expr) bool {
	switch e := unwrapParens(x).(type) {
	case *ast.Ident:
		return isPackageGlobalIdent(e)
	case *ast.SelectorExpr:
		typeInfo := GetTypeInfo()
		_, isVariable := typeInfo.info.Uses[e.Sel].(*types.Var)
		return isVariable && typeInfo.info.Selections[e] == nil
	}
	return false
}

func arrayOperandHasCell(x ast.Expr) bool {
	if isPackageVariable(x) {
		return true
	}
	switch e := unwrapParens(x).(type) {
	case *ast.Ident:
		if isCurrentReceiverIdent(e) || isVarBare(e.Name) || isGoPtrVar(e.Name) {
			return false
		}
		_, isRangeVar := rangeLoopVars[e.Name]
		return !isRangeVar
	case *ast.SelectorExpr:
		selection := GetTypeInfo().info.Selections[e]
		return selection != nil && selection.Kind() == types.FieldVal
	}
	return false
}
