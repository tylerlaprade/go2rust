package plain

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"strings"
)

type pathKind int

const (
	notPath pathKind = iota
	programPath
	folderPath
	systemText
	systemFolder
)

type pathPlan struct {
	pathValues    map[types.Object]pathKind
	pathFunctions map[types.Object]pathKind
}

const (
	pathDir  = "path/filepath.Dir"
	pathJoin = "path/filepath.Join"
)

func (j *judge) pathKind(x ast.Expr) pathKind {
	switch v := ast.Unparen(x).(type) {
	case *ast.Ident:
		return j.pathValues[j.object(v)]
	case *ast.CallExpr:
		switch j.functionName(v) {
		case "os.Getenv":
			return systemText
		case pathDir, pathJoin:
			if len(v.Args) == 0 {
				return notPath
			}
			switch j.pathKind(v.Args[0]) {
			case notPath:
				return notPath
			case programPath, folderPath:
				return folderPath
			case systemText, systemFolder:
				return systemFolder
			}
		}
		return j.pathFunctions[j.callee(v)]
	}
	return notPath
}

func (j *judge) planPaths() {
	j.pathPlan = pathPlan{map[types.Object]pathKind{}, map[types.Object]pathKind{}}
	var calls []*ast.CallExpr
	var functions []*ast.FuncDecl
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			switch v := n.(type) {
			case *ast.CallExpr:
				calls = append(calls, v)
				if j.functionName(v) == "os.Executable" {
					j.executable(v)
				}
			case *ast.FuncDecl:
				functions = append(functions, v)
			}
		}
	}
	for changed := true; changed; {
		changed = false
		learn := func(known map[types.Object]pathKind, obj types.Object, kind pathKind) {
			if kind != notPath && known[obj] == notPath {
				known[obj] = kind
				changed = true
			}
		}
		for _, f := range j.Syntax {
			for n := range ast.Preorder(f) {
				if x, ok := n.(ast.Expr); ok && j.pathKind(x) != notPath {
					if v := j.newLocal(x); v != nil {
						learn(j.pathValues, v, j.pathKind(x))
					}
				}
			}
		}
		for _, start := range j.TypesInfo.InitOrder {
			if j.pathKind(start.Rhs) == systemText {
				learn(j.pathValues, start.Lhs[0], systemText)
			}
		}
		for _, d := range functions {
			learn(j.pathFunctions, j.TypesInfo.Defs[d.Name], j.returnedPath(d))
		}
	}
	for _, c := range calls {
		if j.functionName(c) == pathJoin {
			j.joinsNames(c)
		}
	}
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			x, ok := n.(ast.Expr)
			if id, named := n.(*ast.Ident); named && j.TypesInfo.Uses[id] == nil {
				continue
			}
			if ok && j.pathKind(x) != notPath && !j.keepsPath(x) {
				j.no(x, "a path may contain bytes outside UTF-8 here")
			}
		}
	}
}

func (j *judge) executable(c *ast.CallExpr) {
	s, branch := j.checkedFirst(c)
	if s == nil {
		j.no(c, "the program's path and its error need a separate check")
		return
	}
	j.reads[s] = branch
	j.pathValues[branch.value] = programPath
}

func (j *judge) returnedPath(d *ast.FuncDecl) pathKind {
	results := j.TypesInfo.Defs[d.Name].(*types.Func).Signature().Results()
	if d.Body == nil || results.Len() != 1 || results.At(0).Name() != "" || !types.Identical(results.At(0).Type(), types.Typ[types.String]) {
		return notPath
	}
	kind := notPath
	for n := range ast.Preorder(d.Body) {
		r, ok := n.(*ast.ReturnStmt)
		if !ok || j.enclosing(r) != d {
			continue
		}
		next := j.pathKind(r.Results[0])
		if next == notPath {
			return notPath
		}
		if kind != notPath && kind != next && (kind.fromSystem() || next.fromSystem()) {
			return notPath
		}
		if kind == notPath || next < kind {
			kind = next
		}
	}
	return kind
}

func (j *judge) joinsNames(c *ast.CallExpr) {
	if c.Ellipsis.IsValid() || len(c.Args) == 0 {
		j.no(c, "it joins a list, or nothing")
		return
	}
	if j.pathKind(c.Args[0]) == notPath {
		return
	}
	if len(c.Args) < 2 || j.pathKind(c.Args[0]) != folderPath {
		j.no(c, "the first part isn't a folder found from the program's own path")
		return
	}
	for _, x := range c.Args[1:] {
		name := j.TypesInfo.Types[x].Value
		if name == nil || !plainName(constant.StringVal(name)) {
			j.no(x, "it joins something other than a fixed plain name")
		}
	}
}

func plainName(name string) bool {
	return strings.Trim(name, ".") != "" && !strings.ContainsAny(name, "/\\:\x00")
}

func (j *judge) keepsPath(x ast.Expr) bool {
	switch p := j.parents[x].(type) {
	case *ast.AssignStmt:
		return p.Tok == token.DEFINE && j.newLocal(x) != nil
	case *ast.ValueSpec:
		return j.outsideFunctions(p) && j.pathKind(x) == systemText
	case *ast.ReturnStmt:
		d, ok := j.enclosing(p).(*ast.FuncDecl)
		return ok && j.pathFunctions[j.TypesInfo.Defs[d.Name]] != notPath
	case *ast.BinaryExpr:
		return j.comparesSystemText(p)
	case *ast.CallExpr:
		name := j.functionName(p)
		if j.textToWrite(p) != nil {
			return j.pathKind(x) == systemText
		}
		return takesPath[name] || (name == pathDir || name == pathJoin) && p.Args[0] == x || j.printsText(p)
	}
	return false
}

func (e *writer) pathType(kind pathKind) string {
	if kind == systemText {
		e.helpers["os_string"] = "use std::ffi::OsString;"
		return "OsString"
	}
	e.helpers["path"] = "use std::path::PathBuf;"
	return "PathBuf"
}

func (e *writer) ownPath(*ast.CallExpr) string {
	return e.library("env") + "::current_exe()"
}

func (e *writer) folderOf(c *ast.CallExpr) string {
	if e.pathKind(c.Args[0]) == programPath {
		return e.expr(c.Args[0]).method("parent").method("unwrap").method("to_path_buf").code
	}
	e.helpers["clean"] = tidyPath
	e.helpers["folder_of"] = folderOf
	if e.pathKind(c.Args[0]) == notPath {
		e.helpers["folder"] = textFolder
		return "folder(" + e.lend(c, c.Args[0]) + ")"
	}
	return "folder_of(" + e.pathRef(c.Args[0]) + ")"
}

func (e *writer) joinPath(c *ast.CallExpr) string {
	if e.pathKind(c.Args[0]) == notPath {
		e.helpers["clean"] = tidyPath
		e.helpers["join"] = textJoin
		var parts []string
		for _, part := range c.Args {
			parts = append(parts, e.lend(c, part))
		}
		return "join(&[" + strings.Join(parts, ", ") + "])"
	}
	code := e.expr(c.Args[0])
	for _, name := range c.Args[1:] {
		code = code.method("join", e.expr(name).code)
	}
	return code.code
}
