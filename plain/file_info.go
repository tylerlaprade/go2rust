package plain

import (
	"go/ast"
	"go/types"
)

func (j *judge) ownOpenFile(c *ast.CallExpr) bool {
	sel, ok := c.Fun.(*ast.SelectorExpr)
	if !ok {
		return false
	}
	file := j.object(sel.X)
	_, open := j.files[file]
	return open || j.created[file]
}

func (j *judge) asksAboutFile(c *ast.CallExpr) {
	if j.callee(c).Signature().Recv() == nil {
		j.fixedPath(c.Args[0])
		j.handles[c] = true
	} else if j.ownOpenFile(c) {
		j.fileMethod(c)
	} else {
		j.no(c, "it asks about a file that the function doesn't open itself")
		return
	}
	var err *types.Var
	if s, branch := j.checkedFirst(c); s != nil {
		j.fileInfos[branch.value] = true
		j.reads[s] = branch
		if branch.used {
			err = branch.err
		}
	} else {
		if set, ok := j.parents[c].(*ast.AssignStmt); ok && len(set.Lhs) == 2 && isBlank(set.Lhs[0]) {
			j.handles[set.Lhs[0]] = true
		}
		err = j.testsFailure(c)
	}
	if err != nil {
		j.no(c, "it uses the reason why a file can't be looked up")
	}
}

func (e *writer) askAboutFile(c *ast.CallExpr) string {
	if len(c.Args) == 0 {
		return e.unread(c, e.expr(c.Fun.(*ast.SelectorExpr).X)+".metadata()")
	}
	return e.unread(c, e.library("fs")+"::metadata("+e.pathRef(c.Args[0])+")")
}

func (e *writer) fileSize(c *ast.CallExpr) string {
	return "(" + e.expr(c.Fun.(*ast.SelectorExpr).X) + ".len() as i64)"
}

func (e *writer) isFolder(c *ast.CallExpr) string {
	return e.expr(c.Fun.(*ast.SelectorExpr).X) + ".is_dir()"
}
