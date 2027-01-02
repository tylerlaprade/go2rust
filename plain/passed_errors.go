package plain

import (
	"go/ast"
	"go/token"
	"go/types"
)

var saysWhy = map[string]bool{"os.Executable": true, runCommand: true, "os.Stat": true, "os.Lstat": true, "os.File.Stat": true, "os.Open": true, "os.Create": true, "os.Remove": true, "os.Mkdir": true, "os.MkdirAll": true, "os.WriteFile": true, "os.File.WriteString": true, "bufio.Writer.WriteString": true, "bufio.Writer.Flush": true, "bufio.Scanner.Err": true}

func (j *judge) boxLibraryErrors() {
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			set, ok := n.(*ast.AssignStmt)
			if !ok || set.Tok != token.DEFINE || len(set.Rhs) != 1 || !saysWhy[j.functionName(set.Rhs[0])] {
				continue
			}
			if err := j.TypesInfo.Defs[set.Lhs[len(set.Lhs)-1].(*ast.Ident)]; err != nil {
				j.boxes.library[err] = true
			}
		}
	}
}

func (j *judge) passesUp(id *ast.Ident) bool {
	if !j.boxes.library[j.object(id)] {
		return false
	}
	switch p := j.parents[id].(type) {
	case *ast.ReturnStmt:
		return true
	case *ast.CallExpr:
		return j.boxes.made[p]
	}
	return false
}

func (j *judge) passedAtOnce(c *ast.CallExpr) *types.Var {
	if !j.boxes.atOnce[c] {
		return nil
	}
	d := j.enclosing(c).(*ast.FuncDecl)
	return j.TypesInfo.Defs[d.Name].(*types.Func).Signature().Results().At(0)
}

func (j *judge) namesPath(err *types.Var, path ast.Expr) {
	j.pathErrors[err] = j.pathErrors[err] || j.systemPath(path)
}

func (j *judge) passedAsText() {
	if !j.bytePaths() {
		return
	}
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			id, named := n.(*ast.Ident)
			c, called := n.(*ast.CallExpr)
			if named && j.passesUp(id) || called && j.boxes.atOnce[c] {
				j.no(n, "an error that names a path is passed on, and a path in this program may contain bytes outside UTF-8")
			}
		}
	}
}

func (e *writer) passesAlone(test *ast.IfStmt, err *types.Var) bool {
	if outer, ok := e.parents[test].(*ast.IfStmt); ok && outer.Else == ast.Stmt(test) {
		return false
	}
	return err != nil && test.Else == nil && e.boxes.library[err] && e.passesOn(test.Body, err)
}

func (e *writer) passedError(r *ast.ReturnStmt, x ast.Expr) string {
	text := e.expr(x).code
	if e.scannersError(e.object(x)) {
		text += ".as_str()"
	}
	return e.give(r, "Err("+text+".into())")
}
