package plain

import (
	"go/ast"
	"go/constant"
	"strconv"
)

var sizedInts = map[int64]string{
	0:  "isize>().map(|n| n as i64)",
	8:  "i8>().map(i64::from)",
	16: "i16>().map(i64::from)",
	32: "i32>().map(i64::from)",
	64: "i64>()",
}

func parsesNumber(name string) bool {
	return name == "strconv.Atoi" || name == "strconv.ParseInt"
}

func (j *judge) numberTestedWithMore(c *ast.CallExpr) bool {
	test, value := j.readInHeader(c)
	if test == nil || !parsesNumber(j.functionName(c)) || j.addressTaken(value) {
		return false
	}
	_, more := tests(test.Cond)
	return len(more) > 0
}

func (j *judge) parsesInt(c *ast.CallExpr) {
	if !j.between(c.Args[1], 10, 10) {
		j.no(c, "strconv.ParseInt reads a base other than 10")
	}
	if size, fixed := j.fixedCount(c.Args[2]); !fixed || sizedInts[size] == "" {
		j.no(c, "strconv.ParseInt reads a size Rust has no type for")
	}
	if !j.onlyTested(c) {
		j.no(c, "strconv.ParseInt's error is used for more than a test, or its value is read after an error")
	}
}

func (e *writer) parseSized(c *ast.CallExpr) string {
	size, _ := e.fixedCount(c.Args[2])
	return e.expr(c.Args[0]).postfix() + ".parse::<" + sizedInts[size]
}

func (j *judge) fixedCount(x ast.Expr) (int64, bool) {
	k := j.TypesInfo.Types[x].Value
	if k == nil {
		return 0, false
	}
	return constant.Int64Val(constant.ToInt(k))
}

func cutsText(name string) bool {
	return name == "strings.TrimSpace" || name == "strings.TrimPrefix" || name == "strings.TrimSuffix"
}

func (j *judge) changesText(c *ast.CallExpr) {
	switch name := j.functionName(c); name {
	case "strings.ToUpper", "strings.ToLower":
		if !j.stringsOf(c.Args[0]).known(ascii) {
			j.no(c, name+" can receive text outside ASCII")
		}
	case "strings.Repeat":
		if count, fixed := j.fixedCount(c.Args[1]); fixed && count < 0 {
			j.no(c, "strings.Repeat is asked for less than nothing")
		}
	case "strings.Replace":
		if _, fixed := j.fixedCount(c.Args[3]); !fixed {
			j.no(c, "strings.Replace has a count that isn't fixed")
		}
	case "strings.TrimPrefix", "strings.TrimSuffix":
		if _, sum := ast.Unparen(c.Args[0]).(*ast.BinaryExpr); j.TypesInfo.Types[c.Args[0]].Value == nil && (sum || j.callsFunction(c.Args[0])) {
			j.no(c, "the text "+name+" cuts is worked out again when there's nothing to cut")
		}
	}
}

func (e *writer) repeat(c *ast.CallExpr) string {
	count := e.index(c.Args[1])
	if !e.positiveBound(c.Args[1]) {
		count = "usize::try_from(" + e.expr(c.Args[1]).code + ").unwrap()"
	}
	return e.expr(c.Args[0]).method("repeat", count).code
}

func (e *writer) replace(c *ast.CallExpr) string {
	method, limit := "replace", ""
	if len(c.Args) == 4 {
		if most, _ := e.fixedCount(c.Args[3]); most >= 0 {
			method, limit = "replacen", ", "+strconv.FormatInt(most, 10)
		}
	}
	return e.expr(c.Args[0]).method(method, e.ref(c.Args[1]), e.ref(c.Args[2])+limit).code
}

func cutEnd(method string) callRule {
	return func(e *writer, c *ast.CallExpr) string {
		return predicate(method)(e, c) + ".unwrap_or(" + e.ref(c.Args[0]) + ")"
	}
}
