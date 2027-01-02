package plain

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"strconv"
)

type readerPlan struct {
	reads map[*ast.AssignStmt]errorBranch
	data  map[types.Object]bool
	raw   map[types.Object]bool
	paths map[ast.Expr]bool
	ifs   map[*ast.IfStmt]*types.Var

	parsed map[*ast.CallExpr]bool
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
	return libraryName(fn)
}

func libraryName(obj types.Object) string {
	path := obj.Pkg().Path()
	if fn, ok := obj.(*types.Func); ok {
		if recv := fn.Signature().Recv(); recv != nil {
			named, ok := types.Unalias(pointsTo(recv.Type())).(*types.Named)
			if !ok {
				return fn.FullName()
			}
			path += "." + named.Obj().Name()
		}
	}
	return path + "." + obj.Name()
}

func (j *judge) object(x ast.Expr) types.Object {
	if id, ok := ast.Unparen(x).(*ast.Ident); ok {
		return j.TypesInfo.ObjectOf(id)
	}
	return nil
}

func (j *judge) planReader(f *ast.File) {
	if j.reads == nil {
		j.readerPlan = readerPlan{reads: map[*ast.AssignStmt]errorBranch{}, data: map[types.Object]bool{}, raw: map[types.Object]bool{}, paths: map[ast.Expr]bool{}, ifs: map[*ast.IfStmt]*types.Var{}, parsed: map[*ast.CallExpr]bool{}}
	}
	for n := range ast.Preorder(f) {
		c, ok := n.(*ast.CallExpr)
		if !ok {
			continue
		}
		switch j.functionName(c) {
		case makeCommand:
			j.planCommand(c)
		case "math/big.NewInt":
			if j.newLocal(c) != nil {
				j.randomBound(c)
			}
		case "crypto/rand.Int":
			j.checkSecureDraw(c)
		case "net.ParseCIDR":
			j.parseNetwork(c)
		case "net.IPNet.Contains", "net.IPNet.String", "net.IPMask.String":
			j.networkMethod(c)
		case "os.ReadFile":
			s, b := j.checkedFirst(c)
			test, value := j.readInHeader(c)
			switch {
			case test != nil:
				j.ifs[test] = value
				j.data[value] = true
			case s == nil || b.used:
				j.no(c, "a read may expose its error or partial data")
				continue
			default:
				j.reads[s] = b
				j.data[b.value] = true
			}
			path, ok := c.Args[0].(*ast.IndexExpr)
			if ok && j.isArgList(path.X) {
				j.paths[path.X] = true
			} else if !is(j.TypesInfo.TypeOf(c.Args[0]), types.IsString) {
				j.no(c, "the file path is not a string")
			}
		case "strconv.Atoi", "strconv.ParseInt":
			s, b := j.checkedFirst(c)
			test, value := j.readInHeader(c)
			switch {
			case test != nil && !j.addressTaken(value):
				j.ifs[test] = value
			case s != nil && !b.used && !j.addressTaken(b.value):
				j.reads[s] = b
			default:
				continue
			}
			j.parsed[c] = true
		case "strings.Split":
			j.checkSeparator(c)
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

func (j *judge) readInHeader(c *ast.CallExpr) (*ast.IfStmt, *types.Var) {
	set, ok := j.parents[c].(*ast.AssignStmt)
	if !ok || set.Tok != token.DEFINE || len(set.Lhs) != 2 {
		return nil, nil
	}
	test, ok := j.parents[set].(*ast.IfStmt)
	if !ok || test.Init != set {
		return nil, nil
	}
	value, _ := j.object(set.Lhs[0]).(*types.Var)
	err, _ := j.object(set.Lhs[1]).(*types.Var)
	first, _ := tests(test.Cond)
	check, ok := first.(*ast.BinaryExpr)
	if !ok || value == nil || err == nil || check.Op != token.EQL || j.object(check.X) != err || !j.TypesInfo.Types[check.Y].IsNil() {
		return nil, nil
	}
	for n := range ast.Preorder(test) {
		id, ok := n.(*ast.Ident)
		if !ok || id == ast.Unparen(check.X) {
			continue
		}
		used := j.TypesInfo.Uses[id]
		if used == err || used == value && id.Pos() > test.Body.End() {
			return nil, nil
		}
	}
	return test, value
}

func tests(cond ast.Expr) (first ast.Expr, rest []ast.Expr) {
	if both, ok := cond.(*ast.BinaryExpr); ok && both.Op == token.LAND {
		first, rest = tests(both.X)
		return first, append(rest, both.Y)
	}
	return cond, nil
}

func (j *judge) addressTaken(v *types.Var) bool {
	for id, used := range j.TypesInfo.Uses {
		if used != v {
			continue
		}
		if at, ok := j.parents[id].(*ast.UnaryExpr); ok && at.Op == token.AND {
			return true
		}
	}
	return false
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
	if ok && (j.builtin(c) == "len" || j.data[obj] && j.rawConversion(c) || j.raw[obj] && j.functionName(c) == "fmt.Print" || j.data[obj] && j.lends(c, id)) {
		return true
	}
	j.no(id, "file bytes may not be valid UTF-8 here")
	return true
}

func (e *writer) readFile(c *ast.CallExpr) string {
	if e.isArgIndex(c.Args[0]) {
		return e.library("fs") + "::read(" + e.expr(c.Args[0]).code + ")"
	}
	return e.library("fs") + "::read(" + e.pathRef(c.Args[0]) + ")"
}

func (j *judge) isArgIndex(x ast.Expr) bool {
	idx, ok := ast.Unparen(x).(*ast.IndexExpr)
	return ok && j.isArgList(idx.X)
}

func (e *writer) splitAfter(c *ast.CallExpr) string {
	e.helpers["split_after"] = splitBytes
	x := c.Args[0]
	var data string
	if e.rawConversion(x) {
		data = e.expr(x.(*ast.CallExpr).Args[0]).prefix("&").code
	} else {
		data = e.expr(x).method("as_bytes").code
	}
	sep := constant.StringVal(e.TypesInfo.Types[c.Args[1]].Value)
	return "split_after(" + data + ", " + strconv.Itoa(int(sep[0])) + ")"
}

func (e *writer) print(c *ast.CallExpr) string {
	if len(c.Args) == 0 {
		return ""
	}
	if parts := e.bytePrint(c); parts != nil {
		return e.writeBytes(parts, false)
	}
	d := e.shown(c)
	if d.Len() == 0 {
		return ""
	}
	return e.prompt(c, d)
}

const splitBytes = `
pub(super) fn split_after(bytes: &[u8], sep: u8) -> impl Iterator<Item = &[u8]> {
    let last = bytes.is_empty() || bytes.last() == Some(&sep);
    bytes.split_inclusive(move |&b| b == sep).chain(last.then_some(&bytes[bytes.len()..]))
}
`

const writeBytes = `
pub(super) fn write_bytes(parts: &[&[u8]]) {
    use std::io::{IsTerminal, Write};
    let mut bytes = parts.concat();
    let mut out = std::io::stdout().lock();
    if cfg!(windows) && out.is_terminal() {
        let readable = |c: std::str::Utf8Chunk| c.valid().to_owned() + &"\u{fffd}".repeat(c.invalid().len());
        bytes = bytes.utf8_chunks().map(readable).collect::<String>().into_bytes();
    }
    out.write_all(&bytes).and_then(|()| out.flush()).expect("failed printing to stdout");
}
`
