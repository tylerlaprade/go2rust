package plain

import (
	"go/ast"
	"go/constant"
	"strconv"
	"strings"
)

func (j *judge) splits(x ast.Expr) bool { return j.functionName(x) == "strings.Split" }

func (j *judge) joinsList(c *ast.CallExpr, x ast.Expr) bool {
	return j.functionName(c) == "strings.Join" && c.Args[0] == x
}

func (j *judge) tail(v *ast.SliceExpr) bool {
	if c, ok := j.parents[v].(*ast.CallExpr); ok && (j.joinsList(c, v) || j.commandList(c, v)) {
		return v.High == nil && j.object(v.X) != nil && borrowedList(j.TypesInfo.TypeOf(v.X)) != nil
	}
	return j.rangeTail(v)
}

func (j *judge) checkSeparator(c *ast.CallExpr) {
	if len(c.Args) != 2 || j.TypesInfo.Types[c.Args[1]].Value == nil {
		j.no(c, "the separator could be empty")
	}
}

func (e *writer) pieces(c *ast.CallExpr, text string) string {
	if constant.StringVal(e.TypesInfo.Types[c.Args[1]].Value) == "" {
		return text + ".chars()"
	}
	return text + ".split(" + e.expr(c.Args[1]).code + ")"
}

func (j *judge) byteSplit(c *ast.CallExpr) bool {
	if !j.splits(c) || !j.fileText(c.Args[0]) {
		return false
	}
	sep := j.TypesInfo.Types[c.Args[1]].Value
	return sep != nil && len(constant.StringVal(sep)) == 1
}

func (e *writer) split(c *ast.CallExpr) string {
	if e.byteSplit(c) {
		sep := constant.StringVal(e.TypesInfo.Types[c.Args[1]].Value)
		text, _ := e.bytePlace(c.Args[0])
		return text + ".split(|&b| b == " + strconv.Itoa(int(sep[0])) + ").map(<[u8]>::to_vec).collect::<Vec<_>>()"
	}
	return e.pieces(c, e.expr(c.Args[0]).postfix()) + ".map(String::from).collect::<Vec<_>>()"
}

func (e *writer) join(c *ast.CallExpr) string {
	list := strings.TrimPrefix(e.expr(c.Args[0]).postfix(), "vec!")
	if list == "[]" {
		list = "Vec::<String>::new()"
	}
	return atom(list).method("join", e.ref(c.Args[1])).code
}

func (e *writer) splitLoop(loop *ast.RangeStmt) string {
	c, piece := loop.X.(*ast.CallExpr), e.object(loop.Value)
	text := e.expr(c.Args[0]).postfix()
	if e.TypesInfo.Types[c.Args[0]].Addressable() && !e.keptWhile(loop, c.Args[0]) {
		text = e.value(c.Args[0]).postfix()
	}
	over := e.pieces(c, text)
	if constant.StringVal(e.TypesInfo.Types[c.Args[1]].Value) == "" {
		return over + ".map(String::from)"
	}
	e.borrows[piece] = textLiteral
	return over
}

func (e *writer) keptWhile(loop *ast.RangeStmt, x ast.Expr) bool {
	v := e.object(x)
	return v != nil && !e.assigns(loop.Body, v)
}
