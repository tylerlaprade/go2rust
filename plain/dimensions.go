package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"slices"

	"go2rust/rules"
)

func (e *writer) countParameters() {
	e.dimensions = map[types.Object]bool{}
	for _, file := range e.Syntax {
		for _, decl := range file.Decls {
			fn, ok := decl.(*ast.FuncDecl)
			if !ok || fn.Recv != nil {
				continue
			}
			f := e.TypesInfo.Defs[fn.Name].(*types.Func)
			if e.visible[f] {
				continue
			}
			params := f.Signature().Params()
			before := len(e.dimensions)
			for i := 0; i < params.Len(); i++ {
				v := params.At(i)
				if types.Identical(v.Type(), types.Typ[types.Int]) && e.calledWithSizes(f, i) {
					e.dimensions[v] = true
				}
			}
			if len(e.dimensions) == before {
				continue
			}
			e.countLoops(fn.Body)
			for v := range params.Variables() {
				if !e.unsigned[v] {
					delete(e.dimensions, v)
				}
			}
		}
	}
}

func (e *writer) calledWithSizes(f *types.Func, i int) bool {
	called := false
	for id, obj := range e.TypesInfo.Uses {
		if obj != f {
			continue
		}
		call, ok := e.parents[id].(*ast.CallExpr)
		if !ok || call.Fun != id || i >= len(call.Args) {
			return false
		}
		x := call.Args[i]
		if e.builtin(x) != "len" && !e.between(x, 0, 1<<63-1) {
			return false
		}
		called = true
	}
	return called
}

func (e *writer) lineNumber(id *ast.Ident, sum *ast.BinaryExpr) bool {
	if sum.Op != token.ADD || sum.X != id || !e.between(sum.Y, 1, 1) {
		return false
	}
	call, ok := e.parents[sum].(*ast.CallExpr)
	if !ok || !slices.Contains([]string{"fmt.Println", "fmt.Printf", "fmt.Print", "fmt.Sprintf"}, e.functionName(call)) {
		return false
	}
	for parent := e.parents[call]; parent != nil; parent = e.parents[parent] {
		if loop, ok := parent.(*ast.RangeStmt); ok && e.object(loop.Key) == e.object(id) {
			return true
		}
	}
	return false
}

func (e *writer) repeatedRows(init *ast.AssignStmt, loop *ast.ForStmt) string {
	if init.Tok != token.DEFINE || len(init.Lhs) != 1 || len(init.Rhs) != 1 || len(loop.Body.List) != 1 || e.ranges[loop] == nil {
		return ""
	}
	list, ok := init.Rhs[0].(*ast.CompositeLit)
	if !ok || len(list.Elts) != 0 {
		return ""
	}
	cond := loop.Cond.(*ast.BinaryExpr)
	if cond.Op != token.LSS || !e.between(loop.Init.(*ast.AssignStmt).Rhs[0], 0, 0) || !e.positiveBound(cond.Y) {
		return ""
	}
	obj := e.object(init.Lhs[0])
	store, ok := loop.Body.List[0].(*ast.AssignStmt)
	if !ok || len(store.Lhs) != 1 || e.object(store.Lhs[0]) != obj || e.builtin(store.Rhs[0]) != "append" {
		return ""
	}
	call := store.Rhs[0].(*ast.CallExpr)
	if len(call.Args) != 2 || call.Ellipsis.IsValid() || e.object(call.Args[0]) != obj {
		return ""
	}
	row, ok := call.Args[1].(*ast.CompositeLit)
	if !ok || len(row.Elts) > 0 || borrowedList(e.typ(row)) == nil || e.object(cond.Y) == obj {
		return ""
	}
	if e.builtin(cond.Y) == "len" {
		return ""
	}
	for _, file := range e.Syntax {
		for _, group := range file.Comments {
			if group.Pos() > loop.Pos() && group.End() < loop.End() {
				return ""
			}
		}
	}
	if limit := e.object(cond.Y); e.dimensions[limit] && e.keepsRows(obj, store) {
		e.rowCounts[obj] = limit
	}
	typ := ": " + e.rust(obj.Type())
	if e.returnedLocal(obj) {
		typ = ""
	}
	return rules.CommentMark(loop.Pos()) + "let mut " + e.name(obj) + typ + " = vec![vec![]; " + e.index(cond.Y) + "];\n"
}

func (e *writer) returnedLocal(obj types.Object) bool {
	for n := range ast.Preorder(e.fn.Node) {
		ret, ok := n.(*ast.ReturnStmt)
		if ok && len(ret.Results) == 1 && e.object(ret.Results[0]) == obj {
			return true
		}
	}
	return false
}
func (e *writer) mutableRow(loop *ast.ForStmt, counter types.Object) string {
	cond := loop.Cond.(*ast.BinaryExpr)
	bound := e.object(cond.Y)
	if cond.Op != token.LSS || bound == nil || !e.between(loop.Init.(*ast.AssignStmt).Rhs[0], 0, 0) {
		return ""
	}
	var owner types.Object
	var indexes []*ast.IndexExpr
	for n := range ast.Preorder(loop.Body) {
		id, ok := n.(*ast.Ident)
		if !ok || e.TypesInfo.Uses[id] != counter {
			continue
		}
		idx, ok := e.parents[id].(*ast.IndexExpr)
		if !ok || idx.Index != id {
			return ""
		}
		table := e.object(idx.X)
		if table == nil || e.rowCounts[table] != bound || owner != nil && owner != table {
			return ""
		}
		owner = table
		indexes = append(indexes, idx)
	}
	if owner == nil {
		return ""
	}
	for n := range ast.Preorder(loop.Body) {
		id, ok := n.(*ast.Ident)
		if !ok || e.TypesInfo.Uses[id] != owner {
			continue
		}
		idx, ok := e.parents[id].(*ast.IndexExpr)
		if !ok || e.object(idx.Index) != counter {
			return ""
		}
		switch parent := e.parents[idx].(type) {
		case *ast.AssignStmt:
			if len(parent.Lhs) != 1 || parent.Lhs[0] != idx || e.builtin(parent.Rhs[0]) != "append" {
				return ""
			}
		case *ast.CallExpr:
			if e.builtin(parent) != "append" || parent.Args[0] != idx {
				return ""
			}
		default:
			return ""
		}
	}
	for _, idx := range indexes {
		e.items[idx] = e.name(counter)
	}
	return "&mut " + e.name(owner)
}

func (e *writer) keepsRows(owner types.Object, init *ast.AssignStmt) bool {
	for id, obj := range e.TypesInfo.Uses {
		if obj != owner {
			continue
		}
		if set, ok := e.parents[id].(*ast.AssignStmt); ok && set != init && slices.Contains(set.Lhs, ast.Expr(id)) {
			return false
		}
	}
	return true
}
