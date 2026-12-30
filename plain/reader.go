package plain

import (
	"go/ast"
	"go/constant"
	"go/types"
	"strconv"
	"strings"
)

type readerPlan struct {
	reads map[*ast.AssignStmt]errorBranch
	data  map[types.Object]bool
	raw   map[types.Object]bool
	paths map[ast.Expr]bool
}

func (j *judge) functionName(x ast.Expr) string {
	c, ok := x.(*ast.CallExpr)
	if !ok {
		return ""
	}
	fn := j.callee(c)
	if fn == nil || fn.Pkg() == nil || fn.Pkg() == j.Types {
		return ""
	}
	return fn.Pkg().Path() + "." + fn.Name()
}

func (j *judge) object(x ast.Expr) types.Object {
	if id, ok := ast.Unparen(x).(*ast.Ident); ok {
		return j.TypesInfo.ObjectOf(id)
	}
	return nil
}

func (j *judge) planReader(f *ast.File) {
	if j.reads == nil {
		j.readerPlan = readerPlan{reads: map[*ast.AssignStmt]errorBranch{}, data: map[types.Object]bool{}, raw: map[types.Object]bool{}, paths: map[ast.Expr]bool{}}
	}
	for n := range ast.Preorder(f) {
		c, ok := n.(*ast.CallExpr)
		if !ok {
			continue
		}
		switch j.functionName(c) {
		case "os.ReadFile":
			s, b := j.checkedFirst(c)
			if s == nil || b.used {
				j.no(c, "a read may expose its error or partial data")
				continue
			}
			j.reads[s] = b
			j.data[b.value] = true
			path, ok := c.Args[0].(*ast.IndexExpr)
			if ok && j.isArgList(path.X) {
				j.paths[path.X] = true
			} else if !is(j.TypesInfo.TypeOf(c.Args[0]), types.IsString) {
				j.no(c, "the file path is not a string")
			}
		case "strings.SplitAfter":
			loop, ok := j.parents[c].(*ast.RangeStmt)
			if !ok || loop.X != c || len(c.Args) != 2 || loop.Value == nil {
				j.no(c, "the split pieces are kept outside a loop")
				continue
			}
			sep := j.TypesInfo.Types[c.Args[1]].Value
			if sep == nil || len(constant.StringVal(sep)) != 1 {
				j.no(c, "the separator is not one fixed byte")
			}
			if obj := j.object(loop.Value); obj != nil && obj.Name() != "_" {
				j.raw[obj] = true
			} else {
				j.no(c, "the split pieces are counted without reading them")
			}
		}
	}
}

func (j *judge) rawConversion(x ast.Expr) bool {
	c, ok := x.(*ast.CallExpr)
	return ok && j.TypesInfo.Types[c.Fun].IsType() && is(j.TypesInfo.TypeOf(c), types.IsString) && len(c.Args) == 1 && j.data[j.object(c.Args[0])]
}

func (j *judge) readerUse(id *ast.Ident) bool {
	obj := j.TypesInfo.Uses[id]
	if !j.data[obj] && !j.raw[obj] {
		return false
	}
	c, ok := j.parents[id].(*ast.CallExpr)
	if ok && (j.builtin(c) == "len" || j.data[obj] && j.rawConversion(c) || j.raw[obj] && j.functionName(c) == "fmt.Print") {
		return true
	}
	j.no(id, "file bytes may not be valid UTF-8 here")
	return true
}

func (e *writer) readFile(c *ast.CallExpr) string {
	var path string
	if idx, ok := c.Args[0].(*ast.IndexExpr); ok && e.isArgList(idx.X) {
		path = "std::env::args_os().nth(" + e.index(idx.Index) + ").unwrap()"
	} else {
		path = e.ref(c.Args[0])
	}
	return "std::fs::read(" + path + ")"
}

func (e *writer) splitAfter(c *ast.CallExpr) string {
	e.helpers["split_after"] = splitBytes
	x := c.Args[0]
	var data string
	if e.rawConversion(x) {
		data = "&" + e.expr(x.(*ast.CallExpr).Args[0])
	} else {
		data = e.expr(x) + ".as_bytes()"
	}
	sep := constant.StringVal(e.TypesInfo.Types[c.Args[1]].Value)
	return "split_after(" + data + ", " + strconv.Itoa(int(sep[0])) + ")"
}

func (e *writer) print(c *ast.CallExpr) string {
	if len(c.Args) == 0 {
		return ""
	}
	raw := false
	for _, x := range c.Args {
		if e.raw[e.object(x)] {
			raw = true
		}
	}
	if !raw {
		var d display
		for _, x := range c.Args {
			d.show(e, x, "{}")
		}
		if d.Len() == 0 {
			return ""
		}
		return e.prompt(c, &d)
	}
	var parts []string
	for _, x := range c.Args {
		part := e.expr(x)
		if !e.raw[e.object(x)] {
			part += ".as_bytes()"
		}
		parts = append(parts, part)
	}
	bytes := parts[0]
	if len(parts) > 1 {
		bytes = "&[" + strings.Join(parts, ", ") + "].concat()"
	}
	e.helpers["write_bytes"] = writeBytes
	return "write_bytes(" + bytes + ")"
}

const splitBytes = `
pub(super) fn split_after(bytes: &[u8], sep: u8) -> impl Iterator<Item = &[u8]> {
    let last = bytes.is_empty() || bytes.last() == Some(&sep);
    bytes.split_inclusive(move |&b| b == sep).chain(last.then_some(&bytes[bytes.len()..]))
}
`

const writeBytes = `
pub(super) fn write_bytes(bytes: &[u8]) {
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    #[cfg(windows)]
    if std::io::IsTerminal::is_terminal(&out) {
        let mut rest = bytes;
        let mut text = String::new();
        while let Err(e) = std::str::from_utf8(rest) {
            text.push_str(std::str::from_utf8(&rest[..e.valid_up_to()]).unwrap());
            text.push(char::REPLACEMENT_CHARACTER);
            rest = &rest[e.valid_up_to()+1..];
        }
        text.push_str(std::str::from_utf8(rest).unwrap());
        let _ = out.write_all(text.as_bytes());
        let _ = out.flush();
        return;
    }
    if let Err(error) = out.write_all(bytes).and_then(|_| out.flush())
        && cfg!(unix) && error.kind() == std::io::ErrorKind::BrokenPipe
    {
        std::process::exit(141);
    }
}
`
