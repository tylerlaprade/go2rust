package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"slices"
)

func (j *judge) sorts(c *ast.CallExpr) bool {
	switch j.functionName(c) {
	case "sort.Slice", "sort.SliceStable":
		return true
	}
	return false
}

type sliceOrder struct {
	fields     []int
	descending bool
	floating   bool
}

func (j *judge) sortKey(x ast.Expr, list types.Object) (types.Object, []int) {
	var fields []int
	for {
		switch part := x.(type) {
		case *ast.SelectorExpr:
			sel := j.TypesInfo.Selections[part]
			if sel == nil || sel.Kind() != types.FieldVal || sel.Indirect() {
				return nil, nil
			}
			fields = slices.Concat(sel.Index(), fields)
			x = part.X
		case *ast.IndexExpr:
			if j.object(part.X) != list {
				return nil, nil
			}
			return j.object(part.Index), fields
		default:
			return nil, nil
		}
	}
}

func (j *judge) sliceOrder(c *ast.CallExpr) (sliceOrder, bool) {
	list, ok := j.object(c.Args[0]).(*types.Var)
	if !ok || list.Kind() != types.LocalVar || packageVariable(list) || borrowedList(list.Type()) == nil || j.loans[list] || j.view(c.Args[0]) {
		return sliceOrder{}, false
	}
	less, ok := c.Args[1].(*ast.FuncLit)
	if !ok || len(less.Body.List) != 1 {
		return sliceOrder{}, false
	}
	ret, ok := less.Body.List[0].(*ast.ReturnStmt)
	if !ok || len(ret.Results) != 1 {
		return sliceOrder{}, false
	}
	cmp, ok := ret.Results[0].(*ast.BinaryExpr)
	if !ok || cmp.Op != token.LSS && cmp.Op != token.GTR {
		return sliceOrder{}, false
	}
	key := j.TypesInfo.TypeOf(cmp.X)
	if !is(key, types.IsInteger|types.IsString|types.IsFloat) || j.textOf(key) != nil {
		return sliceOrder{}, false
	}
	left, fields := j.sortKey(cmp.X, list)
	right, other := j.sortKey(cmp.Y, list)
	params := j.TypesInfo.TypeOf(less).(*types.Signature).Params()
	i, k := params.At(0), params.At(1)
	if !slices.Equal(fields, other) || !(left == i && right == k || left == k && right == i) {
		return sliceOrder{}, false
	}
	return sliceOrder{fields, (cmp.Op == token.GTR) != (left == k), is(key, types.IsFloat)}, true
}

func (e *writer) sortSlice(c *ast.CallExpr) string {
	order, _ := e.sliceOrder(c)
	list := e.expr(c.Args[0])
	if !order.descending && !order.floating && len(order.fields) == 0 {
		return list.method("sort").code
	}
	a, b := e.temp("a", "left"), e.temp("b", "right")
	defer delete(e.active, spelling(a))
	defer delete(e.active, spelling(b))
	left, right := a, b
	if order.descending {
		left, right = b, a
	}
	if len(order.fields) > 0 {
		t := borrowedList(e.typ(c.Args[0])).Elem()
		left, right = e.fields(left, t, order.fields), "&"+e.fields(right, t, order.fields)
	}
	comparison := left + ".cmp(" + right + ")"
	if order.floating {
		comparison = left + ".partial_cmp(" + right + ").unwrap_or(std::cmp::Ordering::Equal)"
	}
	return list.method("sort_by", "|"+a+", "+b+"| "+comparison).code
}
