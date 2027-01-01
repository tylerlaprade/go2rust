package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"slices"
)

type fileTest struct {
	call *ast.CallExpr
	err  *types.Var
}

var takesPath = map[string]bool{"os.Open": true, "os.ReadFile": true, "os.Create": true, "os.Remove": true, "os.Lstat": true, "os.Stat": true, "os.Mkdir": true, "os.MkdirAll": true, "os.WriteFile": true}

func (j *judge) systemPath(path ast.Expr) bool {
	return j.isArgIndex(path) || j.pathArgs[j.object(path)] || j.pathKind(path) != notPath
}

func (j *judge) worksOut(path ast.Expr) bool {
	_, sum := ast.Unparen(path).(*ast.BinaryExpr)
	_, call := ast.Unparen(path).(*ast.CallExpr)
	return j.TypesInfo.Types[path].Value == nil && (sum || call || !j.isArgIndex(path) && j.callsFunction(path))
}

func (j *judge) changesFile(c *ast.CallExpr) {
	path := ast.Expr(nil)
	if j.functionName(c) == "os.Remove" {
		path = c.Args[0]
		j.handles[c] = true
	} else {
		file := j.object(c.Fun.(*ast.SelectorExpr).X)
		if j.writers[file] != nil {
			file = j.writers[file]
		} else if !j.created[file] {
			j.no(c, "the file it writes to isn't one the function creates")
			return
		} else if at := j.wrapped[file]; at != 0 && at < c.Pos() {
			j.no(c, "a writer already writes to this file")
			return
		}
		path = j.filePaths[file]
		j.fileMethod(c)
	}
	if err := j.testsFailure(c); err != nil {
		if j.functionName(c) == "os.Remove" {
			if j.worksOut(path) {
				j.no(c, "the path is worked out again for its error")
			}
		} else {
			j.keepsPathOf(j.writtenFile(c))
		}
		j.namesPath(err, path)
	}
}

func (j *judge) testsFailure(c *ast.CallExpr) *types.Var {
	switch j.parents[c].(type) {
	case *ast.ExprStmt, *ast.DeferStmt:
		return nil
	case *ast.ReturnStmt:
		if err := j.passedAtOnce(c); err != nil {
			return err
		}
	}
	test, err := j.failureTested(c)
	if test == nil {
		j.no(c, "the error isn't tested where it's returned")
		return nil
	}
	j.fileTests[test] = fileTest{c, err}
	if set := j.parents[c].(*ast.AssignStmt); test.Init != set {
		j.testedNext[set] = true
	}
	return err
}

func (j *judge) failureTested(c *ast.CallExpr) (*ast.IfStmt, *types.Var) {
	set, ok := j.parents[c].(*ast.AssignStmt)
	if !ok || set.Tok != token.DEFINE || len(set.Rhs) != 1 {
		return nil, nil
	}
	last := len(set.Lhs) - 1
	for _, x := range set.Lhs[:last] {
		if x.(*ast.Ident).Name != "_" {
			return nil, nil
		}
	}
	err, _ := j.TypesInfo.Defs[set.Lhs[last].(*ast.Ident)].(*types.Var)
	if err == nil || err.Name() == "_" {
		return nil, nil
	}
	test, ok := j.parents[set].(*ast.IfStmt)
	if block, inBlock := j.parents[set].(*ast.BlockStmt); inBlock {
		if i := slices.Index(block.List, ast.Stmt(set)); i+1 < len(block.List) {
			test, ok = block.List[i+1].(*ast.IfStmt)
			ok = ok && test.Init == nil
		}
	}
	if !ok || test.Init != nil && test.Init != set {
		return nil, nil
	}
	if asked, _ := j.asksIfMissing(test.Cond); asked != nil && j.functionName(c) == "os.Stat" && j.object(asked.Args[0]) == err {
		return test, err
	}
	cmp, ok := test.Cond.(*ast.BinaryExpr)
	if !ok || cmp.Op != token.NEQ && cmp.Op != token.EQL || j.object(cmp.X) != err || !j.TypesInfo.Types[cmp.Y].IsNil() {
		return nil, nil
	}
	used := false
	for n := range ast.Preorder(j.parents[set]) {
		id, ok := n.(*ast.Ident)
		if !ok || j.TypesInfo.Uses[id] != err || id == ast.Unparen(cmp.X) {
			continue
		}
		if cmp.Op == token.EQL || id.Pos() < test.Body.Pos() || id.Pos() > test.Body.End() {
			return nil, nil
		}
		if call, ok := j.parents[id].(*ast.CallExpr); !j.passesUp(id) && (!ok || !j.printsText(call) && j.functionName(call) != "os.IsNotExist") {
			return nil, nil
		}
		used = true
	}
	if !used {
		return test, nil
	}
	return test, err
}

func (e *writer) fileFailure(test *ast.IfStmt) string {
	t := e.fileTests[test]
	call := e.expr(t.call)
	if asked, not := e.asksIfMissing(test.Cond); asked != nil {
		return "if " + not + call + ".is_err_and(|error| error.kind() == " + e.library("io") + "::ErrorKind::NotFound) " + e.stmt(test.Body)
	}
	if t.err == nil {
		tested := ".is_err() "
		if test.Cond.(*ast.BinaryExpr).Op == token.EQL {
			tested = ".is_ok() "
		}
		return "if " + call + tested + e.stmt(test.Body)
	}
	call = e.failing(t.call)
	if e.passesAlone(test, t.err) {
		return call + "?;\n"
	}
	return "if let Err(" + e.name(t.err) + ") = " + call + " " + e.stmt(test.Body)
}

func (e *writer) failing(c *ast.CallExpr) string {
	call := e.expr(c)
	action, path := "write", ""
	switch e.functionName(c) {
	case "os.MkdirAll", "os.Stat", "os.WriteFile":
		return call
	case "os.Mkdir":
		action, path = "mkdir", e.pathRef(c.Args[0])
	case "os.Remove":
		action, path = "remove", e.pathRef(c.Args[0])
	default:
		path = e.namedPath(e.writtenFile(c))
	}
	e.namesFailedFile()
	return call + ".map_err(|error| file_error(\"" + action + "\", " + path + ", &error))"
}

func (e *writer) pathRef(path ast.Expr) string {
	if e.isArgIndex(path) {
		return "&" + e.expr(path)
	}
	if _, call := ast.Unparen(path).(*ast.CallExpr); call && e.pathKind(path) != notPath {
		return e.expr(path)
	}
	return e.ref(path)
}

func (j *judge) writtenFile(c *ast.CallExpr) types.Object {
	file := j.object(c.Fun.(*ast.SelectorExpr).X)
	if j.writers[file] != nil {
		return j.writers[file]
	}
	return file
}

func (j *judge) keepsPathOf(file types.Object) {
	path := j.filePaths[file]
	if j.worksOut(path) || j.TypesInfo.Types[path].Value == nil && !j.systemPath(path) || j.namedTwice(path) {
		j.keptPath[file] = "path"
	}
}

func (j *judge) namedTwice(path ast.Expr) bool {
	v := j.object(path)
	if v == nil {
		return false
	}
	for id, other := range j.TypesInfo.Defs {
		if _, ok := other.(*types.Var); ok && other != v && id.Name == v.Name() && j.enclosing(id) == j.enclosing(path) {
			return true
		}
	}
	return false
}

func (j *judge) openedJustBefore(c *ast.CallExpr, file types.Object) bool {
	set := j.parents[c].(*ast.AssignStmt)
	block, ok := j.parents[set].(*ast.BlockStmt)
	if !ok || j.worksOut(j.filePaths[file]) {
		return false
	}
	i := slices.Index(block.List, ast.Stmt(set))
	if i == 0 {
		return false
	}
	closes, ok := block.List[i-1].(*ast.DeferStmt)
	if !ok || j.functionName(closes.Call) != "os.Close" {
		return false
	}
	return j.object(closes.Call.Fun.(*ast.SelectorExpr).X) == file
}

func (j *judge) keepScannedPaths() {
	if len(j.keepsError) == 0 {
		return
	}
	for _, file := range j.scannedLater {
		j.keepsPathOf(file)
	}
}

func (e *writer) keepPath(file types.Object) string {
	if e.keptPath[file] == "" {
		return ""
	}
	name := e.name(file) + "_path"
	if e.taken(unmarked(name)) {
		name = e.temp("path")
	}
	e.keptPath[file] = name
	return "let " + name + " = " + e.value(e.filePaths[file]) + ";\n"
}

func (e *writer) namedPath(file types.Object) string {
	if name := e.keptPath[file]; name != "" {
		return "&" + name
	}
	return e.pathRef(e.filePaths[file])
}

func (e *writer) openedPath(c *ast.CallExpr) string {
	if set, ok := e.parents[c].(*ast.AssignStmt); ok {
		return e.namedPath(e.object(set.Lhs[0]))
	}
	return e.pathRef(c.Args[0])
}

func (e *writer) removeFile(c *ast.CallExpr) string {
	e.helpers["remove"] = removeFile
	return e.unread(c, "remove("+e.pathRef(c.Args[0])+")")
}

func (e *writer) writeText(c *ast.CallExpr) string {
	e.importsWrite()
	text := e.asBytes(c.Args[0], asReference)
	return e.unread(c, e.expr(c.Fun.(*ast.SelectorExpr).X)+".write_all("+text+")")
}

func (e *writer) unread(c *ast.CallExpr, code string) string {
	if _, alone := e.parents[c].(*ast.ExprStmt); alone {
		return "let _ = " + code
	}
	return code
}

const fileError = `
pub(super) fn file_error(action: &str, path: &str, error: &std::io::Error) -> String {
    format!("{action} {path}: {}", message(error))
}
`

const fileErrorBytes = `
pub(super) fn file_error(action: &str, path: impl AsRef<std::ffi::OsStr>, error: &std::io::Error) -> Vec<u8> {
    let path = path.as_ref().as_encoded_bytes();
    [action.as_bytes(), b" ", path, b": ", message(error).as_bytes()].concat()
}
`

const removeFile = `
pub(super) fn remove(path: impl AsRef<std::path::Path>) -> std::io::Result<()> {
    use std::{fs, io::ErrorKind};
    let path = path.as_ref();
    let Err(error) = fs::remove_file(path) else {
        return Ok(());
    };
    match fs::remove_dir(path) {
        Err(second) if second.kind() == ErrorKind::NotADirectory => Err(error),
        result => result,
    }
}
`
