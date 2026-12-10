package rules

import (
	"fmt"
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"strings"

	"go2rust/facts"
)

// ---- Functions (translation_rules.md 3.11, 3.12, 4.5).

// funcDecl writes a function, or a method as an associated function of
// its receiver's type.
func (e *Emitter) funcDecl(d *ast.FuncDecl) string {
	if d.Body == nil {
		return e.nativeFunc(d)
	}
	fn := e.facts.Funcs[d]
	saved := e.fn
	e.fn = fn
	defer func() { e.fn = saved }()

	var params []string
	var prologue strings.Builder
	impl := ""
	if d.Recv != nil {
		recv := fn.Sig.Recv()
		impl = e.implHeader(recv.Type())
		if _, isPtr := recv.Type().(*types.Pointer); isPtr {
			params = append(params, e.param(recv, &prologue))
		} else {
			params = append(params, "mut self")
			if recv.Name() != "" && recv.Name() != "_" && e.facts.ShapeOf(recv) == facts.Shared {
				fmt.Fprintf(&prologue, "let %s = Ptr::new(self);\n", ident(recv.Name()))
			}
		}
	}
	for i := 0; i < fn.Sig.Params().Len(); i++ {
		params = append(params, e.param(fn.Sig.Params().At(i), &prologue))
	}
	if fn.Sig.Variadic() {
		// The last parameter is already a slice.
	}
	tparams := e.typeParams(fn.Sig.TypeParams())
	if d.Recv != nil {
		// A method's type parameters are its receiver type's, on the impl.
		tparams = ""
	}
	res := e.tupleType(fn.Sig.Results())
	head := fmt.Sprintf("%spub fn %s%s(%s)", docComment(d.Doc), ident(d.Name.Name), tparams, strings.Join(params, ", "))
	if res != "()" {
		head += " -> " + res
	}
	body := prologue.String() + e.funcBody(fn, d.Body)
	out := head + " {\n" + body + "}\n"
	if d.Name.Name == "main" && d.Recv == nil && e.pkg.Name() == "main" {
		out = strings.Replace(out, "pub fn main()", "pub fn main_go()", 1)
	}
	if d.Name.Name == "init" && d.Recv == nil {
		// A package may have several init functions; each is called in
		// order by the package's initializer.
		out = strings.Replace(out, "pub fn init()", fmt.Sprintf("pub fn init_%d()", d.Pos()), 1)
	}
	if impl != "" {
		out = impl + " {\n" + out + "}\n"
	}
	return out + "\n"
}

// implHeader opens the impl block of a method's receiver type.
func (e *Emitter) implHeader(t types.Type) string {
	if p, ok := t.(*types.Pointer); ok {
		t = p.Elem()
	}
	n, ok := types.Unalias(t).(*types.Named)
	if !ok {
		return "impl " + e.rustType(t)
	}
	tps := n.TypeParams()
	if tps.Len() == 0 {
		return "impl " + ident(n.Obj().Name())
	}
	var names []string
	for i := 0; i < tps.Len(); i++ {
		names = append(names, ident(tps.At(i).Obj().Name()))
	}
	return "impl" + e.typeParams(tps) + " " + ident(n.Obj().Name()) + "<" + strings.Join(names, ", ") + ">"
}

// param writes one parameter. A shared parameter is copied into a
// variable of its own at the top of the function (1.2).
func (e *Emitter) param(v *types.Var, prologue *strings.Builder) string {
	name := ident(v.Name())
	if v.Name() == "" || v.Name() == "_" {
		name = e.fresh("_unused")
	}
	if e.facts.ShapeOf(v) == facts.Shared {
		fmt.Fprintf(prologue, "let %s = Ptr::new(%s);\n", name, name)
		return name + ": " + e.rustType(v.Type())
	}
	return "mut " + name + ": " + e.rustType(v.Type())
}

// typeParams writes a generic parameter list with each constraint's
// bound (4.8).
func (e *Emitter) typeParams(tps *types.TypeParamList) string {
	if tps == nil || tps.Len() == 0 {
		return ""
	}
	var ps []string
	for i := 0; i < tps.Len(); i++ {
		tp := tps.At(i)
		ps = append(ps, ident(tp.Obj().Name())+": "+e.bound(tp.Constraint()))
	}
	return "<" + strings.Join(ps, ", ") + ">"
}

// bound is the Rust bound of a Go constraint.
func (e *Emitter) bound(c types.Type) string {
	iface, ok := c.Underlying().(*types.Interface)
	if !ok {
		return "GoValue"
	}
	if iface.NumMethods() > 0 {
		return "GoValue + " + unsupported("constraint with methods", c)
	}
	if n, ok := types.Unalias(c).(*types.Named); ok && n.Obj().Name() == "comparable" && n.Obj().Pkg() == nil {
		return "GoValue + GoEq"
	}
	if iface.IsComparable() && iface.NumEmbeddeds() == 0 {
		return "GoValue + GoEq"
	}
	if iface.NumEmbeddeds() > 0 {
		// A union of types: the operations its types share.
		return "GoValue + GoEq + GoBasic"
	}
	return "GoValue"
}

// funcBody writes a function's statements. A function with a defer runs
// them inside a defer scope, with its results as variables (3.12).
func (e *Emitter) funcBody(fn *facts.Func, body *ast.BlockStmt) string {
	var b strings.Builder
	// Named results are variables, zero at the start.
	for _, r := range fn.Results {
		if r.Name() != "_" {
			b.WriteString(e.declareVar(r, e.zeroValue(r.Type())))
		}
	}
	if !fn.HasDefer {
		return b.String() + e.stmtList(body.List) + e.fallOffEnd(fn)
	}
	results := e.resultVars(fn)
	for i, r := range results {
		if i < len(fn.Results) && fn.Results[i].Name() != "_" {
			continue
		}
		fmt.Fprintf(&b, "let %s = Ptr::new(%s);\n", r, e.zeroValue(fn.Sig.Results().At(i).Type()))
	}
	b.WriteString("defer_scope(|defers| {\n")
	b.WriteString(e.stmtList(body.List))
	b.WriteString("});\n")
	var loads []string
	for i, r := range results {
		if i < len(fn.Results) && fn.Results[i].Name() != "_" {
			loads = append(loads, e.readVar(fn.Results[i]))
		} else {
			loads = append(loads, r+".load()")
		}
	}
	if len(loads) == 1 {
		b.WriteString(loads[0] + "\n")
	} else if len(loads) > 1 {
		b.WriteString("(" + strings.Join(loads, ", ") + ")\n")
	}
	return b.String()
}

// fallOffEnd ends a function that Go lets fall off its end only when it
// returns nothing; others end in a return or a panic, and Rust needs no
// tail.
func (e *Emitter) fallOffEnd(fn *facts.Func) string {
	if fn.Sig.Results().Len() > 0 && fn.Results != nil {
		// A named-results function may end in a bare return only; Rust
		// still wants a value on paths it cannot prove unreachable.
		return "return " + e.namedResultsValue(fn) + ";\n"
	}
	if fn.Sig.Results().Len() > 0 {
		return "unreachable!(\"go2rust: missing return\")\n"
	}
	return ""
}

// resultVars names the result variables of a function with a defer: its
// named results, or one variable per result when they are unnamed.
func (e *Emitter) resultVars(fn *facts.Func) []string {
	var rs []string
	for i := 0; i < fn.Sig.Results().Len(); i++ {
		v := fn.Sig.Results().At(i)
		if v.Name() != "" && v.Name() != "_" {
			rs = append(rs, ident(v.Name()))
		} else {
			rs = append(rs, fmt.Sprintf("result%d", i))
		}
	}
	return rs
}

// namedResultsValue reads a function's named results, for a bare return.
func (e *Emitter) namedResultsValue(fn *facts.Func) string {
	var vs []string
	for _, r := range fn.Results {
		vs = append(vs, e.readVar(r))
	}
	if len(vs) == 1 {
		return vs[0]
	}
	return "(" + strings.Join(vs, ", ") + ")"
}

// nativeFunc is a function Go declares without a body: the runtime
// implements it.
func (e *Emitter) nativeFunc(d *ast.FuncDecl) string {
	fn := e.facts.Types.Defs[d.Name].(*types.Func)
	sig := fn.Type().(*types.Signature)
	var params, args []string
	for i := 0; i < sig.Params().Len(); i++ {
		p := sig.Params().At(i)
		n := fmt.Sprintf("a%d", i)
		params = append(params, n+": "+e.rustType(p.Type()))
		args = append(args, n)
	}
	res := e.tupleType(sig.Results())
	head := fmt.Sprintf("pub fn %s(%s)", ident(d.Name.Name), strings.Join(params, ", "))
	if res != "()" {
		head += " -> " + res
	}
	return fmt.Sprintf("%s {\n    gort::native::%s::%s(%s)\n}\n\n", head, nativeModule(e.pkg.Path()), ident(d.Name.Name), strings.Join(args, ", "))
}

// nativeModule is the runtime module of a package's natives.
func nativeModule(path string) string {
	return strings.NewReplacer("/", "_", ".", "_").Replace(path)
}

// ---- Declarations of types, variables and constants (3.1).

func (e *Emitter) genDecl(d *ast.GenDecl) string {
	var b strings.Builder
	for _, s := range d.Specs {
		switch s := s.(type) {
		case *ast.TypeSpec:
			b.WriteString(e.typeSpec(s, d))
		case *ast.ValueSpec:
			if d.Tok == token.CONST {
				b.WriteString(e.constSpec(s, d))
			} else {
				b.WriteString(e.globalVarSpec(s, d))
			}
		case *ast.ImportSpec:
		}
	}
	return b.String()
}

// typeSpec declares a named type: a struct, a newtype, or for an
// interface the trait its values' methods are called through.
func (e *Emitter) typeSpec(s *ast.TypeSpec, d *ast.GenDecl) string {
	obj := e.facts.Types.Defs[s.Name].(*types.TypeName)
	doc := docComment(s.Doc)
	if doc == "" && len(d.Specs) == 1 {
		doc = docComment(d.Doc)
	}
	if obj.IsAlias() {
		return fmt.Sprintf("%spub type %s = %s;\n\n", doc, ident(s.Name.Name), e.rustType(obj.Type()))
	}
	named := obj.Type().(*types.Named)
	name := ident(s.Name.Name)
	tparams := e.typeParams(named.TypeParams())
	switch u := named.Underlying().(type) {
	case *types.Struct:
		return doc + e.structDecl(name, tparams, u, named) + e.goTypeImpls(named)
	case *types.Interface:
		return doc + e.interfaceDecl(name, u)
	default:
		flags := ""
		if types.Comparable(u) {
			flags += ", compare"
		}
		if b, ok := u.(*types.Basic); ok && b.Info()&types.IsOrdered != 0 {
			flags += ", order"
		}
		return fmt.Sprintf("%s#[derive(Clone)]\npub struct %s%s(pub %s);\ngo_newtype!(%s%s, %s%s);\n", doc, name, tparams, e.rustType(u), name, typeArgsOf(named), e.rustType(u), flags) + e.goTypeImpls(named)
	}
}

// typeArgsOf is a generic type's own parameters as arguments: <T, U>.
func typeArgsOf(n *types.Named) string {
	tps := n.TypeParams()
	if tps.Len() == 0 {
		return ""
	}
	var names []string
	for i := 0; i < tps.Len(); i++ {
		names = append(names, ident(tps.At(i).Obj().Name()))
	}
	return "<" + strings.Join(names, ", ") + ">"
}

// structDecl declares a struct with plain fields; Clone is Go's copy.
func (e *Emitter) structDecl(name, tparams string, st *types.Struct, named *types.Named) string {
	var b strings.Builder
	fmt.Fprintf(&b, "#[derive(Clone)]\npub struct %s%s {\n", name, tparams)
	var fields []string
	for i := 0; i < st.NumFields(); i++ {
		f := st.Field(i)
		fname := fieldIdent(st, i)
		fields = append(fields, fname)
		fmt.Fprintf(&b, "    pub %s: %s,\n", fname, e.rustType(f.Type()))
	}
	b.WriteString("}\n")
	args := typeArgsOf(named)
	compare := ""
	if types.Comparable(named) {
		// Go's == compares every field but the blank ones.
		var cmp []string
		for i := 0; i < st.NumFields(); i++ {
			if st.Field(i).Name() != "_" {
				cmp = append(cmp, fieldIdent(st, i))
			}
		}
		compare = " compare { " + strings.Join(cmp, ", ") + " }"
	}
	fmt.Fprintf(&b, "go_struct!(%s%s { %s }%s);\n", name, args, strings.Join(fields, ", "), compare)
	return b.String()
}

// fieldIdent is a struct field's Rust name: blank fields are numbered.
func fieldIdent(st *types.Struct, i int) string {
	f := st.Field(i)
	if f.Name() == "_" {
		return fmt.Sprintf("_blank%d", i)
	}
	return ident(f.Name())
}

// interfaceDecl declares the trait that an interface's values are called
// through; Iface implements it by looking the method up on the value's
// dynamic type (4.6).
func (e *Emitter) interfaceDecl(name string, it *types.Interface) string {
	var b strings.Builder
	fmt.Fprintf(&b, "pub trait %s {\n", name)
	var impls strings.Builder
	for i := 0; i < it.NumMethods(); i++ {
		m := it.Method(i)
		sig := m.Type().(*types.Signature)
		var ps, as, ts []string
		for j := 0; j < sig.Params().Len(); j++ {
			p := fmt.Sprintf("a%d", j)
			ts = append(ts, e.rustType(sig.Params().At(j).Type()))
			ps = append(ps, p+": "+ts[j])
			as = append(as, p)
		}
		res := e.tupleType(sig.Results())
		head := fmt.Sprintf("fn %s(&self%s)", ident(m.Name()), prefixComma(ps))
		if res != "()" {
			head += " -> " + res
		}
		fmt.Fprintf(&b, "    %s;\n", head)
		fmt.Fprintf(&impls, "    %s {\n        let f: fn(&Val%s) -> %s = unsafe { std::mem::transmute(self.method(%q)) };\n        f(self.val()%s)\n    }\n",
			head, prefixComma(ts), res, m.Id(), prefixComma(as))
	}
	b.WriteString("}\n")
	fmt.Fprintf(&b, "impl %s for Iface {\n%s}\n\n", name, impls.String())
	return b.String()
}

func prefixComma(xs []string) string {
	if len(xs) == 0 {
		return ""
	}
	return ", " + strings.Join(xs, ", ")
}

// constSpec declares constants by name, with go/types' values.
func (e *Emitter) constSpec(s *ast.ValueSpec, d *ast.GenDecl) string {
	var b strings.Builder
	b.WriteString(docComment(s.Doc))
	for _, n := range s.Names {
		if n.Name == "_" {
			continue
		}
		c := e.facts.Types.Defs[n].(*types.Const)
		t := c.Type()
		if b, ok := t.(*types.Basic); ok && b.Info()&types.IsUntyped != 0 {
			t = types.Default(t)
		}
		fmt.Fprintf(&b, "pub const %s: %s = %s;\n", ident(n.Name), e.rustType(t), e.constValue(c.Val(), t))
	}
	return b.String()
}

// globalVarSpec declares package variables. Each is shared (1.2): a
// static Ptr made on first use. Initialization order is the package
// initializer's job, which assigns them in Go's order.
func (e *Emitter) globalVarSpec(s *ast.ValueSpec, d *ast.GenDecl) string {
	var b strings.Builder
	b.WriteString(docComment(s.Doc))
	for _, n := range s.Names {
		if n.Name == "_" {
			continue
		}
		v := e.facts.Types.Defs[n].(*types.Var)
		t := e.rustType(v.Type())
		fmt.Fprintf(&b, "pub fn %s() -> Ptr<%s> {\n    static V: std::sync::OnceLock<Ptr<%s>> = std::sync::OnceLock::new();\n    V.get_or_init(|| Ptr::new(%s)).clone()\n}\n", ident(n.Name), t, t, e.zeroValue(v.Type()))
	}
	return b.String() + "\n"
}

// constValue writes a constant of a type.
func (e *Emitter) constValue(v constant.Value, t types.Type) string {
	if isNamedNonStruct(t) {
		return ident(types.Unalias(t).(*types.Named).Obj().Name()) + "(" + e.constValue(v, t.Underlying()) + ")"
	}
	b, ok := t.Underlying().(*types.Basic)
	if !ok {
		// nil, or a constant of an interface type.
		return e.zeroValue(t)
	}
	switch {
	case b.Info()&types.IsBoolean != 0:
		return fmt.Sprint(constant.BoolVal(v))
	case b.Info()&types.IsString != 0:
		return goStringLit(constant.StringVal(v))
	case b.Info()&types.IsInteger != 0:
		return intLit(v, b)
	case b.Info()&types.IsFloat != 0:
		return floatLit(v, b)
	case b.Info()&types.IsComplex != 0:
		re, _ := constant.Float64Val(constant.Real(v))
		im, _ := constant.Float64Val(constant.Imag(v))
		return fmt.Sprintf("%s::new(%s, %s)", basicType(b), fmtFloat(re), fmtFloat(im))
	}
	return unsupported("constant", v)
}
