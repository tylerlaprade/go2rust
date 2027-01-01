package plain

import (
	"cmp"
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"slices"
	"strings"

	"go2rust/rules"
)

func failure(t types.Type) bool {
	return t != nil && types.Identical(t, types.Universe.Lookup("error").Type())
}

func isSentinel(o types.Object) bool {
	return o != nil && o.Pkg() != nil && o.Parent() == o.Pkg().Scope() && failure(o.Type())
}

func (j *judge) sentinel(v *ast.ValueSpec) bool {
	if len(v.Names) != 1 || len(v.Values) != 1 || v.Names[0].Name == "_" {
		return false
	}
	c, ok := v.Values[0].(*ast.CallExpr)
	if !ok || len(c.Args) != 1 {
		return false
	}
	fn := j.callee(c)
	return fn != nil && fn.Pkg() != nil && fn.Pkg().Path() == "errors" && fn.Name() == "New" && j.TypesInfo.Types[c.Args[0]].Value != nil
}

func (j *judge) errorCall(c *ast.CallExpr) bool {
	f := j.callee(c)
	if f == nil || f.Pkg() == nil {
		return false
	}
	switch f.Pkg().Path() + "." + f.Name() {
	case "strconv.Atoi":
		if !j.onlyTested(c) && !j.stringsOf(c.Args[0]).known(plainQuoted) {
			j.no(c, "strconv.Atoi may need to quote a non-printable, non-ASCII or escaped character")
		}
	case "strconv.ParseInt":
		j.parsesInt(c)
	case "fmt.Errorf":
		if j.boxes.made[c] {
			j.prints(c, "Sprintf")
		} else if _, ok := j.wrapPrefix(c); !ok {
			j.noError(c, "fmt.Errorf needs a fixed prefix followed by one wrapped error")
		}
		return true
	case "errors.New":
		if len(c.Args) != 1 {
			j.no(c, "errors.New needs a single string")
		}
	case "errors.Is":
		if len(c.Args) != 2 {
			j.no(c, "errors.Is needs two separate errors")
		} else if j.failure != nil {
			j.singleErrorIs(c)
		}
	}
	return false
}

func (j *judge) noError(at ast.Node, why string) {
	j.no(at, why)
	j.whys = append(j.whys, j.boxes.against...)
}

func plainQuoted(s string) bool {
	for _, r := range s {
		if r < ' ' || r > '~' || r == '"' || r == '\\' {
			return false
		}
	}
	return true
}

func (j *judge) wrapPrefix(c *ast.CallExpr) (string, bool) {
	if len(c.Args) != 2 || !failure(j.TypesInfo.TypeOf(c.Args[1])) {
		return "", false
	}
	k := j.TypesInfo.Types[c.Args[0]].Value
	if k == nil {
		return "", false
	}
	prefix, ok := strings.CutSuffix(constant.StringVal(k), "%w")
	return prefix, ok && !strings.Contains(prefix, "%")
}

func (j *judge) compareErrors(v *ast.BinaryExpr) {
	t := j.TypesInfo.Types
	if (failure(t[v.X].Type) || failure(t[v.Y].Type)) && !t[v.X].IsNil() && !t[v.Y].IsNil() && j.failure == nil {
		j.noError(v, "comparing two non-nil errors requires their identity")
	}
}

func (e *writer) errorCheck(v *ast.BinaryExpr) string {
	x := v.X
	if e.TypesInfo.Types[x].IsNil() {
		x = v.Y
	}
	if !failure(e.typ(x)) || !e.TypesInfo.Types[v.X].IsNil() && !e.TypesInfo.Types[v.Y].IsNil() {
		return ""
	}
	if e.boxed(x) || e.boxes.held[e.object(x)] {
		if v.Op == token.NEQ {
			return e.expr(x) + ".is_err()"
		}
		return e.expr(x) + ".is_ok()"
	}
	if v.Op == token.NEQ {
		return e.expr(x) + ".is_some()"
	}
	return e.expr(x) + ".is_none()"
}

func (e *writer) failureType() string {
	if e.failure != nil {
		return "Option<" + e.name(e.failure.Obj()) + ">"
	}
	e.helpers["failure"] = errorType
	return "Option<Failure>"
}

func (e *writer) errorNew(c *ast.CallExpr) string {
	e.failureType()
	return "Some(" + e.newCause(c) + ")"
}
func (e *writer) newCause(c *ast.CallExpr) string {
	return "std::sync::Arc::new(std::io::Error::other(" + e.value(c.Args[0]) + ")) as Failure"
}

func (e *writer) errorWrap(c *ast.CallExpr) string {
	e.failureType()
	e.helpers["context"] = contextError
	e.helpers["wrap"] = wrapError
	prefix, _ := e.wrapPrefix(c)
	return "Some(wrap(" + rules.TextLiteral(prefix) + ", " + e.value(c.Args[1]) + "))"
}

func (e *writer) errorIs(c *ast.CallExpr) string {
	if e.failure != nil {
		same := &ast.BinaryExpr{X: c.Args[0], Op: token.EQL, Y: c.Args[1]}
		return cmp.Or(e.errorCheck(same), e.compareFailures(same))
	}
	e.failureType()
	e.helpers["is_failure"] = isFailure
	err, target := c.Args[0], c.Args[1]
	if e.holding(err).form == reference {
		if e.holding(target).form == reference {
			return "is_failure(" + e.expr(err) + ", " + e.expr(target) + ")"
		}
		if sentinel := e.sentinelRef(target); sentinel != "" {
			return "is_failure(" + e.expr(err) + ", &" + sentinel + ")"
		}
	}
	e.helpers["same_failure"] = sameFailure
	return "same_failure(" + e.errorRef(err) + ", " + e.errorRef(target) + ")"
}

func (e *writer) sentinelRef(x ast.Expr) string {
	obj := e.object(x)
	if sel, ok := ast.Unparen(x).(*ast.SelectorExpr); ok {
		obj = e.TypesInfo.Uses[sel.Sel]
	}
	if !isSentinel(obj) {
		return ""
	}
	if obj.Pkg().Path() == "strconv" {
		return e.parseCause(obj.Name())
	}
	return e.name(obj) + "()"
}

func (e *writer) describe(x ast.Expr) string {
	if e.failure != nil {
		return e.describeOnly(x)
	}
	e.failureType()
	e.helpers["describe"] = describeError
	return "describe(" + e.expr(x) + ".as_ref())"
}

func (e *writer) sentinelFunc(name, message string) string {
	e.failureType()
	return "fn " + name + "() -> Failure {\nstatic VALUE: std::sync::LazyLock<Failure> = std::sync::LazyLock::new(|| std::sync::Arc::new(std::io::Error::other(" + rules.TextLiteral(message) + ")));\nVALUE.clone()\n}\n"
}

func (e *writer) parseInt(c *ast.CallExpr) string {
	if e.onlyTested(c) {
		return e.expr(c.Args[0]) + ".parse::<isize>()"
	}
	if e.boxes.numbers {
		e.helpers["atoi"] = boxedAtoi
		return "atoi(" + e.ref(c.Args[0]) + ")"
	}
	e.failureType()
	e.helpers["context"] = contextError
	e.helpers["wrap"] = wrapError
	e.helpers["atoi"] = strconvAtoi
	e.parseCause("ErrRange")
	e.parseCause("ErrSyntax")
	return "atoi(" + e.ref(c.Args[0]) + ")"
}

func (e *writer) parseCause(which string) string {
	name, message := "invalid_syntax", "invalid syntax"
	if which == "ErrRange" {
		name, message = "out_of_range", "value out of range"
	}
	e.helpers[name] = "pub(super) " + e.sentinelFunc(name, message)
	return name + "()"
}

func (j *judge) errorDestination(x ast.Expr) bool {
	parent := j.parents[x]
	switch v := parent.(type) {
	case *ast.ParenExpr:
		return j.errorDestination(v)
	case *ast.BinaryExpr:
		return failure(j.TypesInfo.TypeOf(v.X)) || failure(j.TypesInfo.TypeOf(v.Y))
	case *ast.AssignStmt:
		if i := slices.Index(v.Rhs, x); i >= 0 && i < len(v.Lhs) {
			return failure(j.TypesInfo.TypeOf(v.Lhs[i]))
		}
	case *ast.ValueSpec:
		if i := slices.Index(v.Values, x); i >= 0 && i < len(v.Names) {
			return failure(j.TypesInfo.TypeOf(v.Names[i]))
		}
	case *ast.ReturnStmt:
		for n := j.parents[v]; n != nil; n = j.parents[n] {
			if f, ok := n.(*ast.FuncDecl); ok {
				rs := j.TypesInfo.Defs[f.Name].(*types.Func).Signature().Results()
				i := slices.Index(v.Results, x)
				return i >= 0 && i < rs.Len() && failure(rs.At(i).Type())
			}
		}
	case *ast.CallExpr:
		if sig, ok := j.TypesInfo.TypeOf(v.Fun).Underlying().(*types.Signature); ok {
			i := slices.Index(v.Args, x)
			return i >= 0 && i < sig.Params().Len() && failure(sig.Params().At(i).Type())
		}
	}
	return false
}

func (e *judge) messageGuard(branch *ast.IfStmt) types.Object {
	cond, ok := branch.Cond.(*ast.BinaryExpr)
	if !ok || cond.Op != token.NEQ || !e.TypesInfo.Types[cond.Y].IsNil() {
		return nil
	}
	obj, ok := e.object(cond.X).(*types.Var)
	if !ok || !failure(obj.Type()) || isSentinel(obj) {
		return nil
	}
	displayed := false
	for n := range ast.Preorder(branch.Body) {
		id, ok := n.(*ast.Ident)
		if !ok || e.TypesInfo.Uses[id] != obj {
			continue
		}
		call, ok := e.parents[id].(*ast.CallExpr)
		if !ok {
			return nil
		}
		if name := e.functionName(call); !e.printsText(call) && name != "fmt.Sprintf" && name != "errors.Is" {
			return nil
		}
		displayed = true
	}
	if !displayed {
		return nil
	}
	return obj
}

func (e *writer) errorRef(x ast.Expr) string {
	if e.holding(x).form == reference {
		return "Some(" + e.expr(x) + ")"
	}
	if e.TypesInfo.Types[x].IsNil() {
		return "None"
	}
	return e.expr(x) + ".as_ref()"
}
