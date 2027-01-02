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
	if branch.used {
		j.pathErrors[branch.err] = true
	}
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
	text := "String"
	if e.bytePaths() {
		text = "Vec<u8>"
	}
	e.helpers["message"] = errorMessage
	e.helpers["executable"] = strings.Replace(executable, "TEXT", text, 1)
	return "executable()"
}

func (e *writer) folderOf(c *ast.CallExpr) string {
	if e.pathKind(c.Args[0]) == notPath {
		e.tidies()
		e.helpers["folder"] = textFolder
		return "folder(" + e.lend(c, c.Args[0]) + ")"
	}
	if e.pathKind(c.Args[0]).fromSystem() {
		e.tidies()
		e.helpers["folder"] = textFolder
		e.helpers["letters"] = letters
		e.helpers["folder_of"] = folderOfSystemText
		return "folder_of(" + e.pathRef(c.Args[0]) + ")"
	}
	e.helpers["dir"] = folderOf
	return "dir(" + e.pathRef(c.Args[0]) + ")"
}

func (e *writer) joinPath(c *ast.CallExpr) string {
	if e.pathKind(c.Args[0]) == notPath {
		e.tidies()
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

func (e *writer) tidies() {
	e.helpers["clean"] = tidyPath
	e.helpers["volume"] = pathVolume
}

const folderOf = `
pub(super) fn dir(path: impl AsRef<std::path::Path>) -> std::path::PathBuf {
    let path = path.as_ref();
    let mut folder = std::path::PathBuf::new();
    for part in path.parent().unwrap_or(path).components() {
        if part == std::path::Component::ParentDir {
            folder.pop();
        } else {
            folder.push(part);
        }
    }
    folder
}
`

const executable = `
pub(super) fn executable() -> Result<std::path::PathBuf, TEXT> {
    let path = if cfg!(target_os = "linux") {
        std::fs::read_link("/proc/self/exe")
            .map_err(|error| format!("readlink /proc/self/exe: {}", message(&error)))?
    } else {
        std::env::current_exe().map_err(|error| message(&error))?
    };
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::ffi::OsStrExt;
        if let Some(name) = path.as_os_str().as_bytes().strip_suffix(b" (deleted)") {
            return Ok(std::ffi::OsStr::from_bytes(name).into());
        }
    }
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::{ffi::OsStrExt, fs::MetadataExt};
        use std::path::{Path, PathBuf};
        let id = |folder: &Path| {
            let found = std::fs::metadata(folder).ok()?;
            Some((found.dev(), found.ino()))
        };
        let called = std::env::args_os().next().unwrap_or_default();
        let name = called.as_bytes();
        if name.contains(&b'/') && !name.starts_with(b"/") {
            let folder = std::env::var_os("PWD")
                .map(PathBuf::from)
                .filter(|folder| folder.is_absolute() && id(folder) == id(".".as_ref()))
                .or_else(|| std::env::current_dir().ok());
            let mut full = folder.unwrap_or_default().into_os_string();
            full.push("/");
            full.push(std::ffi::OsStr::from_bytes(name.strip_prefix(b"./").unwrap_or(name)));
            let full = PathBuf::from(full);
            let place = |path: &Path| Some((id(path.parent()?)?, path.file_name()?.to_owned()));
            if place(&full).is_some_and(|found| Some(found) == place(&path)) {
                return Ok(full);
            }
        }
    }
    Ok(path)
}
`
