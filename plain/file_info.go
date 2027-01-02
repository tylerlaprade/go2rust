package plain

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"strings"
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
	if err != nil && !j.onlyIfMissing(c, err) {
		j.no(c, "it uses the reason why a file can't be looked up")
	}
}

func (j *judge) asksIfMissing(cond ast.Expr) (*ast.CallExpr, string) {
	not := ""
	if u, ok := cond.(*ast.UnaryExpr); ok && u.Op == token.NOT {
		cond, not = u.X, "!"
	}
	if c, ok := cond.(*ast.CallExpr); ok && j.functionName(c) == "os.IsNotExist" {
		return c, not
	}
	return nil, ""
}

func (j *judge) onlyIfMissing(c *ast.CallExpr, err *types.Var) bool {
	if j.callee(c).Signature().Recv() != nil || !j.belowTheProgram(c.Args[0]) {
		return false
	}
	uses, asked := 0, []*ast.CallExpr{}
	for id, v := range j.TypesInfo.Uses {
		if v != err {
			continue
		}
		uses++
		switch p := j.parents[id].(type) {
		case *ast.BinaryExpr:
		case *ast.CallExpr:
			if j.functionName(p) != "os.IsNotExist" {
				return false
			}
			asked = append(asked, p)
		default:
			return false
		}
	}
	tested := false
	for test, t := range j.fileTests {
		if t.call == c {
			first, _ := j.asksIfMissing(test.Cond)
			tested = first == nil || uses == 1
		}
	}
	if !tested {
		return false
	}
	for _, c := range asked {
		j.fileMethod(c)
	}
	return true
}

func (j *judge) belowTheProgram(path ast.Expr) bool {
	k := j.TypesInfo.Types[path].Value
	return k != nil && !strings.ContainsRune(constant.StringVal(k), ':') && strings.TrimLeft(constant.StringVal(k), `/\`) == constant.StringVal(k)
}

func (e *writer) isMissing(c *ast.CallExpr) rustExpr {
	return e.expr(c.Args[0]).method("kind").combine(token.EQL, atom(e.library("io")+"::ErrorKind::NotFound"))
}

func (e *writer) askAboutFile(c *ast.CallExpr) string {
	if e.functionName(c) == "os.File.Stat" {
		return e.expr(c.Fun.(*ast.SelectorExpr).X).method("metadata").code
	}
	return e.library("fs") + "::metadata(" + e.pathRef(c.Args[0]) + ")"
}

func (e *writer) fileSize(c *ast.CallExpr) rustExpr {
	return e.expr(c.Fun.(*ast.SelectorExpr).X).method("len").cast("i64")
}

func (e *writer) isFolder(c *ast.CallExpr) string {
	return e.expr(c.Fun.(*ast.SelectorExpr).X).method("is_dir").code
}
