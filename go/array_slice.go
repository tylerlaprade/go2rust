package main

import (
	"go/ast"
	"go/types"
	"strconv"
	"strings"
)

// writeArrayCellSliceExpression writes a[lo:hi:max] of an array held in a
// cell (a variable, a struct field, or the array a pointer points at) as a
// slice over the cell's own elements: in Go the slice and the array share
// their elements, so a write through either one is seen through the other.
// It reports false for any other slice expression, which keeps its copy.
func writeArrayCellSliceExpression(out *strings.Builder, e *ast.SliceExpr) bool {
	if !goSliceModeEnabled() || e == nil {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	subject := unwrapParens(e.X)
	// (*p)[lo:hi] slices the array p points at, as p[lo:hi] does.
	if star, ok := subject.(*ast.StarExpr); ok {
		if _, isPointer := types.Unalias(typeInfo.GetType(star.X)).(*types.Pointer); isPointer {
			subject = unwrapParens(star.X)
		}
	}
	switch subject.(type) {
	case *ast.Ident, *ast.SelectorExpr:
	default:
		return false
	}
	if isExpressionResultBare(subject) {
		return false
	}
	if ident, ok := subject.(*ast.Ident); ok {
		if _, isRangeVar := rangeLoopVars[ident.Name]; isRangeVar && !identShadowsRangeVar(ident) {
			return false
		}
	}
	subjectType := typeInfo.GetType(subject)
	if subjectType == nil {
		return false
	}
	arrayType := types.Unalias(subjectType)
	if ptr, ok := arrayType.(*types.Pointer); ok {
		arrayType = types.Unalias(ptr.Elem())
	}
	// A defined array type, type Hash [32]byte, is a newtype over a cell
	// of its own that holds the array: h[:] slices that cell.
	var arrayCell strings.Builder
	definedArray := writeDefinedArrayCellHandle(&arrayCell, subject)
	array, ok := arrayType.(*types.Array)
	if definedArray {
		array, ok = arrayType.Underlying().(*types.Array)
	}
	if !ok {
		return false
	}
	length := strconv.FormatInt(array.Len(), 10)
	constructor := "GoSlice::from_array_rc_cell"
	if NeedsConcurrentWrapper() {
		constructor = "GoSlice::from_array_arc_cell"
	}
	WriteWrapperPrefix(out)
	out.WriteString("{ let __array_cell = ")
	if definedArray {
		out.WriteString(arrayCell.String())
		out.WriteString("; ")
	} else {
		TranspileExpressionContext(out, subject, LValue)
		if ident, ok := subject.(*ast.Ident); ok && isPackageGlobalIdent(ident) && !NeedsConcurrentWrapper() {
			// A package variable's GoGlobal gives its own cell by address;
			// clone would be a copy of the array.
			out.WriteString(".address(); ")
		} else {
			out.WriteString(".clone(); ")
		}
	}
	out.WriteString(constructor)
	out.WriteString("(&__array_cell, ")
	writeSliceBoundValue(out, e.Low, "0")
	out.WriteString(", ")
	writeSliceBoundValue(out, e.High, length)
	out.WriteString(", ")
	writeSliceBoundValue(out, e.Max, length)
	out.WriteString(") }")
	WriteWrapperSuffix(out)
	return true
}

// definedArrayNewtype reports whether typ, or what a pointer typ points at,
// is a defined array type the program writes as a newtype over the array's
// cell, type Hash [32]byte, and gives it.
func definedArrayNewtype(typ types.Type) (*types.Named, *types.Array, bool) {
	if typ == nil {
		return nil, nil, false
	}
	if ptr, ok := types.Unalias(typ).(*types.Pointer); ok {
		typ = ptr.Elem()
	}
	named, ok := types.Unalias(typ).(*types.Named)
	if !ok || named.TypeArgs().Len() > 0 {
		return nil, nil, false
	}
	array, ok := named.Underlying().(*types.Array)
	if !ok || strings.HasPrefix(goTypesTypeToRust(named), "[") {
		return nil, nil, false
	}
	return named, array, true
}

// writeDefinedArrayCellHandle writes the cell of the array that expr, a
// value of a defined array type or a pointer to one, holds: the newtype's
// own cell, which a slice of the value shares, as a slice of an array
// shares its elements in Go. It reports false for any other expression.
func writeDefinedArrayCellHandle(out *strings.Builder, expr ast.Expr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || expr == nil {
		return false
	}
	subject := unwrapParens(expr)
	if star, ok := subject.(*ast.StarExpr); ok {
		if _, isPointer := types.Unalias(typeInfo.GetType(star.X)).(*types.Pointer); isPointer {
			subject = unwrapParens(star.X)
		}
	}
	if _, _, ok := definedArrayNewtype(typeInfo.GetType(subject)); !ok {
		return false
	}
	if ident, ok := subject.(*ast.Ident); ok && isCurrentReceiverIdent(ident) {
		out.WriteString(currentReceiverRustName())
		out.WriteString(".0.clone()")
		return true
	}
	if isExpressionResultBare(subject) {
		out.WriteString("(")
		TranspileExpression(out, subject)
		out.WriteString(").0.clone()")
		return true
	}
	out.WriteString("{ let __defined_array = ")
	TranspileExpressionContext(out, subject, LValue)
	if ident, ok := subject.(*ast.Ident); ok && isPackageGlobalIdent(ident) && !NeedsConcurrentWrapper() {
		// A package variable's GoGlobal gives its own cell by address.
		out.WriteString(".address()")
	} else {
		out.WriteString(".clone()")
	}
	out.WriteString("; let __defined_array_cell = __defined_array")
	WriteBorrowMethod(out, false)
	out.WriteString(".as_ref().unwrap().0.clone(); __defined_array_cell }")
	return true
}
