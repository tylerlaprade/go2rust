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
	return rules.CommentMark(loop.Pos()) + "let mut " + e.name(obj) + ": " + e.rust(obj.Type()) + " = vec![vec![]; " + e.index(cond.Y) + "];\n"
}
