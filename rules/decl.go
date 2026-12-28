package rules

import (
	"fmt"
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"sort"
	"strconv"
	"strings"

	"go2rust/facts"
)

// ---- Functions (translation_rules.md 3.11, 3.12, 4.5).

func functionIdent(d *ast.FuncDecl) string {
	if d.Recv != nil {
		return memberIdent(d.Name.Name)
	}
	return ident(d.Name.Name)
}

// funcDecl writes a function, or a method as an associated function of
// its receiver's type, for File to put in an impl block.
func (e *Emitter) funcDecl(d *ast.FuncDecl) string {
	if d.Name.Name == "_" {
		// Nothing can call a function or method named _: Go checks it
		// and drops it.
		return ""
	}
	if d.Body == nil || panicsWith(d, `"unreachable; must be intrinsicified"`) || isAnInstruction(e.pkg.Path(), d) {
		return e.nativeFunc(d)
	}
	fn := e.facts.Funcs[d]
	saved := e.fn
	e.fn = fn
	defer func() { e.fn = saved }()

	var params []string
	var prologue strings.Builder
	if d.Recv != nil {
		recv := fn.Sig.Recv()
		if _, isPtr := recv.Type().(*types.Pointer); isPtr {
			params = append(params, e.param(recv, &prologue))
		} else {
			params = append(params, "mut self")
			if recv.Name() != "" && recv.Name() != "_" && e.facts.ShapeOf(recv) == facts.Shared {
				fmt.Fprintf(&prologue, "let %s = Ptr::new(self);\n", e.localName(recv))
			}
		}
	}
	for i := 0; i < fn.Sig.Params().Len(); i++ {
		params = append(params, e.sigParam(fn.Sig, i, &prologue))
	}
	tparams := e.typeParams(typeParamList(fn.Sig.TypeParams()))
	res := e.tupleType(fn.Sig.Results())
	head := fmt.Sprintf("%spub fn %s%s(%s)", docMark(d.Pos()), functionIdent(d), tparams, strings.Join(params, ", "))
	if res != "()" {
		head += " -> " + res
	}
	stmts := ""
	if !e.isEscapeIntrinsic(d) {
		stmts = e.funcBody(fn, d.Body)
	}
	body := entryMark(d.Body) + prologue.String() + stmts + noFunctionMark
	out := head + " {\n" + body + "}\n"
	if d.Name.Name == "main" && d.Recv == nil && e.pkg.Name() == "main" {
		out = strings.Replace(out, "pub fn main()", "pub fn main_go()", 1)
	}
	if d.Name.Name == "init" && d.Recv == nil {
		// A package may have several init functions; each is called in
		// order by the package's initializer.
		for i, fd := range e.initFuncs() {
			if fd == d {
				out = strings.Replace(out, "pub fn init()", fmt.Sprintf("pub fn init_%d_()", i+1), 1)
			}
		}
	}
	return out + trailingMark(d.Pos(), d.End()) + "\n"
}

func (e *Emitter) isEscapeIntrinsic(d *ast.FuncDecl) bool {
	switch e.pkg.Path() {
	case "internal/abi", "hash/maphash":
	default:
		return false
	}
	return panicsWith(d, `"intrinsic"`)
}

func isAnInstruction(path string, d *ast.FuncDecl) bool {
	if d.Recv != nil {
		return false
	}
	switch path {
	case "math":
		switch d.Name.Name {
		case "Abs", "FMA", "Round", "RoundToEven", "sqrt",
			"Float32bits", "Float32frombits", "Float64bits", "Float64frombits":
			return true
		}
	case "math/bits":
		switch d.Name.Name {
		case "Add64", "Mul64", "Sub64",
			"Len", "Len8", "Len16", "Len32", "Len64",
			"OnesCount", "OnesCount8", "OnesCount16", "OnesCount32", "OnesCount64",
			"TrailingZeros", "TrailingZeros8", "TrailingZeros16", "TrailingZeros32", "TrailingZeros64":
			return true
		}
	}
	return false
}

func panicsWith(d *ast.FuncDecl, message string) bool {
	if len(d.Body.List) != 1 {
		return false
	}
	stmt, ok := d.Body.List[0].(*ast.ExprStmt)
	if !ok {
		return false
	}
	call, ok := stmt.X.(*ast.CallExpr)
	if !ok || len(call.Args) != 1 {
		return false
	}
	fun, ok := call.Fun.(*ast.Ident)
	arg, isLit := call.Args[0].(*ast.BasicLit)
	return ok && fun.Name == "panic" && isLit && arg.Value == message
}

// methodsOf opens the impl block that a method belongs in, which it
// shares with the methods of the same receiver type next to it. It is
// empty for a declaration that isn't a method.
func (e *Emitter) methodsOf(d ast.Decl) string {
	fd, ok := d.(*ast.FuncDecl)
	if !ok || fd.Recv == nil {
		return ""
	}
	sig := e.facts.Types.Defs[fd.Name].Type().(*types.Signature)
	return e.implHeader(sig.Recv().Type(), sig.RecvTypeParams())
}

// implHeader opens the impl block of a method's receiver type. A
// generic type's method has an impl block of its own, over the type
// parameters its receiver names, which may differ from the type's
// declaration (func (p *Pair[A, _]) Key() A).
func (e *Emitter) implHeader(t types.Type, recvTypeParams *types.TypeParamList) string {
	if p, ok := t.(*types.Pointer); ok {
		t = p.Elem()
	}
	n, ok := types.Unalias(t).(*types.Named)
	if !ok {
		return "impl " + e.rustType(t)
	}
	tps := recvTypeParams
	if tps.Len() == 0 {
		return "impl " + e.objName(n.Obj())
	}
	var names []string
	for i := 0; i < tps.Len(); i++ {
		names = append(names, tparamName(tps.At(i)))
	}
	return "impl" + e.typeParams(typeParamList(tps)) + " " + e.objName(n.Obj()) + "<" + strings.Join(names, ", ") + ">"
}

// param writes one parameter. A shared parameter is copied into a
// variable of its own at the top of the function (1.2).
func (e *Emitter) param(v *types.Var, prologue *strings.Builder) string {
	name := e.localName(v)
	if v.Name() == "" || v.Name() == "_" {
		name = e.fresh("_unused")
	}
	if e.facts.ShapeOf(v) == facts.Shared {
		fmt.Fprintf(prologue, "let %s = Ptr::new(%s);\n", name, name)
		return name + ": " + e.rustType(v.Type())
	}
	return "mut " + name + ": " + e.rustType(v.Type())
}

// sigParam is a signature's i'th parameter (param); a variadic one is a
// Variadic, whose pattern takes the slice out.
func (e *Emitter) sigParam(sig *types.Signature, i int, prologue *strings.Builder) string {
	p := e.param(sig.Params().At(i), prologue)
	if sig.Variadic() && i == sig.Params().Len()-1 {
		name, _, _ := strings.Cut(p, ": ")
		return "Variadic(" + name + "): " + e.paramType(sig, i)
	}
	return p
}

// tparamName is a type parameter's Rust name: its own, or for a blank
// one, which Rust does not allow, its place in the list.
func tparamName(tp *types.TypeParam) string {
	if tp.Obj().Name() == "_" {
		return fmt.Sprintf("_T%d_", tp.Index())
	}
	// A type parameter of a type declared in a generic function may hide
	// one of the function's, which the type takes too.
	name := tp.Obj().Name()
	for s := tp.Obj().Parent().Parent(); s != nil; s = s.Parent() {
		if o, ok := s.Lookup(tp.Obj().Name()).(*types.TypeName); ok && isTypeParam(o.Type()) {
			name += "·"
		}
	}
	return ident(name)
}

// typeParams writes a generic parameter list with each constraint's
// bound (4.8).
func (e *Emitter) typeParams(tps []*types.TypeParam) string {
	if len(tps) == 0 {
		return ""
	}
	var ps []string
	for _, tp := range tps {
		ps = append(ps, tparamName(tp)+": "+e.bound(tp))
	}
	return "<" + strings.Join(ps, ", ") + ">"
}

// typeParamList is a list of type parameters as a slice.
func typeParamList(tps *types.TypeParamList) []*types.TypeParam {
	var out []*types.TypeParam
	for i := 0; i < tps.Len(); i++ {
		out = append(out, tps.At(i))
	}
	return out
}

// bound is the Rust bound of a type parameter (4.8): what its
// constraint lets the function do with its values.
func (e *Emitter) bound(tp *types.TypeParam) string {
	iface, ok := tp.Constraint().Underlying().(*types.Interface)
	if !ok {
		return "GoValue"
	}
	bs := []string{"GoValue"}
	if iface.IsComparable() {
		bs = append(bs, "GoEq")
	}
	// The constraint's methods need no bound: a call of one boxes the
	// value and calls through the interface (4.5).
	if c := coreType(tp); c != nil {
		if _, ok := c.(*types.Struct); ok {
			// A struct type and its unnamed struct type share a layout,
			// and Go gives the value no operation of the struct but
			// conversion and literals, which reshape it (4.8).
			return strings.Join(bs, " + ")
		}
		switch u := c.(type) {
		case *types.Array:
			bs = append(bs, "gort::GoArray<Elem = "+e.rustType(u.Elem())+">")
		case *types.Slice:
			bs = append(bs, "gort::GoSeq<Elem = "+e.rustType(u.Elem())+">")
		case *types.Pointer:
			if a, ok := u.Elem().Underlying().(*types.Array); ok {
				bs = append(bs, "gort::GoSeq<Elem = "+e.rustType(a.Elem())+">")
			}
		}
		if class := operationClass(typeTerms(iface)); class != "" {
			// A wider constraint asks for its own operations of the value.
			bs = append(bs, class)
		}
		// One underlying type: the value's operations are that type's.
		return strings.Join(append(bs, "GoUnder<Under = "+e.underType(c)+">"), " + ")
	}
	// A union: the operations every type in it has.
	switch {
	case e.isByteSeq(tp):
		bs = append(bs, "GoBytes")
	case isRuneSeq(tp):
		bs = append(bs, "GoRunes")
	case seqElem(tp) != nil:
		// []T | [N]T | *[N]T: indexes and a length.
		bs = append(bs, "gort::GoSeq<Elem = "+e.rustType(seqElem(tp))+">")
	default:
		if class := operationClass(typeTerms(iface)); class != "" {
			bs = append(bs, class)
		}
	}
	return strings.Join(bs, " + ")
}

// operationClass is the runtime trait with the operations every type of a
// constraint has, or "": each class of numbers has the ones above it.
func operationClass(terms []types.Type) string {
	all := func(f types.BasicInfo) bool {
		for _, t := range terms {
			b, isBasic := t.Underlying().(*types.Basic)
			if !isBasic || b.Info()&f == 0 {
				return false
			}
		}
		return len(terms) > 0
	}
	switch {
	case all(types.IsInteger):
		return "GoInteger"
	case all(types.IsInteger | types.IsFloat):
		return "GoNumber"
	case all(types.IsNumeric):
		// Complex numbers among them: arithmetic without order.
		return "GoNumeric"
	case all(types.IsOrdered):
		return "GoOrdered"
	}
	return ""
}

// funcBody writes a function's statements. A function with a defer runs
// them inside a defer scope, with its results as variables (3.12).
func (e *Emitter) funcBody(fn *facts.Func, body *ast.BlockStmt) string {
	var b strings.Builder
	if id := e.frameID(fn.Node); id != "" && fn.Names["recover"] {
		// Whether the panic runner called this function as a deferred
		// call: only then does its recover() stop the panic (3.12). A
		// function, which a deferred func value names by its code, names
		// its code too.
		check := fmt.Sprintf("gort::panic::deferred_frame(%s)", id)
		if d, ok := fn.Node.(*ast.FuncDecl); ok && d.Recv == nil {
			check = fmt.Sprintf("gort::panic::deferred_frame_of(%s, self::%s%s)", id, ident(d.Name.Name), turbofish(fn.Sig.TypeParams()))
		}
		b.WriteString("let recover_frame = " + check + ";\n")
	}
	// Named results are variables, zero at the start; so is a result
	// named _.
	for _, r := range fn.Results {
		b.WriteString(e.declareVar(r, e.unset(r.Type())))
	}
	if fn.HasDefer && e.returnsFromRange(fn) {
		b.WriteString(e.declareUnnamedResults(fn))
	}
	stmts := e.blockBody(body)
	if !fn.HasDefer {
		return b.String() + stmts + e.fallOffEnd(fn)
	}
	// The defer scope runs the deferred calls when the function
	// returns: where Go's do, at the body's end.
	scope, end := e.deferScope(fn)
	b.WriteString(posMark(body.Rbrace) + scope + "|defers| {\n" + stmts + e.fallOffEnd(fn) + "})" + end + "\n")
	return b.String()
}

// deferScope opens the defer scope of a function, and says what follows
// it. A deferred call can read and change a shared named result, so the
// scope is given it to hold what the body returns. A plain one is the
// body's alone: its value counts when a panic ended the body.
func (e *Emitter) deferScope(fn *facts.Func) (scope, end string) {
	if e.returnsFromRange(fn) {
		return "defer_returning(" + tuple(e.resultVars(fn)) + ", ", ""
	}
	if fn.Results == nil {
		return "defer_scope(", ""
	}
	vars := make([]string, len(fn.Results))
	plain := 0
	for i, r := range fn.Results {
		vars[i] = e.varName(r)
		if e.facts.ShapeOf(r) != facts.Shared {
			vars[i] = "()"
			plain++
		}
	}
	results := tuple(vars)
	switch plain {
	case 0:
		return "defer_returning(" + results + ", ", ""
	case len(vars):
		results = "()"
	}
	return "try_defer_returning(" + results + ", ", ".unwrap_or(" + e.namedResultsValue(fn) + ")"
}

// returnsFromRange reports a function whose results have no names, with a
// return in the body of a range over a function: the iterator can panic
// after that return, and Go keeps the values it left.
func (e *Emitter) returnsFromRange(fn *facts.Func) bool {
	if fn.Results != nil || fn.Sig.Results().Len() == 0 {
		return false
	}
	for n, body := range e.facts.Funcs {
		if _, ok := n.(*ast.RangeStmt); ok && body.HasReturn && body.Sig == fn.Sig {
			return true
		}
	}
	return false
}

func tuple(vs []string) string {
	if len(vs) == 1 {
		return vs[0]
	}
	return "(" + strings.Join(vs, ", ") + ")"
}

func (e *Emitter) frameID(n ast.Node) string {
	switch n := n.(type) {
	case *ast.FuncDecl:
		if f, ok := e.facts.Types.Defs[n.Name].(*types.Func); ok {
			return rustStrLit(frameName(f))
		}
	case *ast.FuncLit:
		file := e.pkg.Scope().Child(e.fileIndex(n.Pos()))
		return fmt.Sprintf("concat!(module_path!(), \":%d\")", n.Pos()-file.Pos())
	}
	return ""
}

// endsInReturn reports a function whose Rust, too, can't reach its end. Go
// accepts a function with results only when its last statement leaves it.
func (e *Emitter) endsInReturn(fn *facts.Func) bool {
	// A goto's labels make the body a loop over its parts (3.10), which
	// does not end where the Go does.
	if fn.HasGoto {
		return false
	}
	switch n := fn.Node.(type) {
	case *ast.FuncDecl:
		return listLeaves(n.Body.List)
	case *ast.FuncLit:
		return listLeaves(n.Body.List)
	}
	return false
}

// leaves reports that Rust sees a statement leave the function where Go
// does. A switch with a fallthrough becomes one if after another (3.7),
// which Rust takes to end.
func leaves(s ast.Stmt) bool {
	switch s := s.(type) {
	case *ast.ReturnStmt, *ast.ExprStmt:
		return true
	case *ast.ForStmt:
		return s.Cond == nil
	case *ast.LabeledStmt:
		return leaves(s.Stmt)
	case *ast.BlockStmt:
		return listLeaves(s.List)
	case *ast.IfStmt:
		return s.Else != nil && leaves(s.Body) && leaves(s.Else)
	case *ast.SwitchStmt:
		return clausesLeave(s.Body)
	case *ast.TypeSwitchStmt:
		return clausesLeave(s.Body)
	case *ast.SelectStmt:
		return clausesLeave(s.Body)
	}
	return false
}

func listLeaves(list []ast.Stmt) bool {
	for i := len(list) - 1; i >= 0; i-- {
		if _, empty := list[i].(*ast.EmptyStmt); !empty {
			return leaves(list[i])
		}
	}
	return false
}

func clausesLeave(body *ast.BlockStmt) bool {
	for _, c := range body.List {
		list := []ast.Stmt(nil)
		switch c := c.(type) {
		case *ast.CaseClause:
			list = c.Body
		case *ast.CommClause:
			list = c.Body
		}
		if !listLeaves(list) {
			return false
		}
	}
	return true
}

// fallOffEnd ends a function that Go lets fall off its end only when it
// returns nothing; others end in a return or a panic, and Rust needs no
// tail.
func (e *Emitter) fallOffEnd(fn *facts.Func) string {
	if fn.Sig.Results().Len() > 0 && e.endsInReturn(fn) {
		return ""
	}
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

// resultVars names the result variables of a function with a return in a
// range over a function: its named results, or one variable per result
// when they are unnamed.
func (e *Emitter) resultVars(fn *facts.Func) []string {
	var rs []string
	for i := 0; i < fn.Sig.Results().Len(); i++ {
		rs = append(rs, e.localName(fn.Sig.Results().At(i)))
	}
	return rs
}

// declareUnnamedResults declares the result variables of a function whose
// results have no names.
func (e *Emitter) declareUnnamedResults(fn *facts.Func) string {
	var b strings.Builder
	for i, r := range e.resultVars(fn) {
		fmt.Fprintf(&b, "let %s = Ptr::<%s>::new_zero();\n", r, e.rustType(fn.Sig.Results().At(i).Type()))
	}
	return b.String()
}

// resultsValue reads a function's result variables.
func (e *Emitter) resultsValue(fn *facts.Func) string {
	if fn.Results != nil {
		return e.namedResultsValue(fn)
	}
	vs := e.resultVars(fn)
	for i := range vs {
		vs[i] += ".load()"
	}
	if len(vs) == 1 {
		return vs[0]
	}
	return "(" + strings.Join(vs, ", ") + ")"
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
		n := e.localName(p)
		if p.Name() == "" || p.Name() == "_" {
			n = fmt.Sprintf("arg%d_", i)
		}
		params = append(params, n+": "+e.paramType(sig, i))
		args = append(args, n)
	}
	res := e.tupleType(sig.Results())
	head := fmt.Sprintf("%spub fn %s(%s)", docMark(d.Pos()), functionIdent(d), strings.Join(params, ", "))
	if res != "()" {
		head += " -> " + res
	}
	if body := trampolineBody(d); body != "" {
		return fmt.Sprintf("%s {\n%s}\n\n", head, body)
	}
	if call := e.linkedCall(d, args); call != "" {
		return fmt.Sprintf("%s {\n    %s\n}\n\n", head, call)
	}
	return fmt.Sprintf("%s {\n    gort::native::%s::%s(%s)\n}\n\n", head, nativeModule(e.pkg.Path()), functionIdent(d), strings.Join(args, ", "))
}

func trampolineBody(d *ast.FuncDecl) string {
	if d.Doc == nil {
		return ""
	}
	for _, c := range d.Doc.List {
		f := strings.Fields(strings.TrimPrefix(c.Text, "//go:cgo_import_dynamic "))
		if !strings.HasPrefix(c.Text, "//go:cgo_import_dynamic ") || len(f) != 3 || f[0]+"_trampoline" != d.Name.Name {
			continue
		}
		return fmt.Sprintf("    %s\n    extern \"C\" {\n        %s\n        static %s: u8;\n    }\n    gort::trampoline(&raw const %s)\n", linkAttribute(strings.Trim(f[2], `"`)), linkName(f[1]), f[0], f[0])
	}
	return ""
}

func linkName(symbol string) string {
	switch symbol {
	case "fdopendir", "readdir_r", "getfsstat":
		return fmt.Sprintf("#[cfg_attr(target_arch = \"x86_64\", link_name = %q)]\n        #[cfg_attr(not(target_arch = \"x86_64\"), link_name = %q)]", symbol+"$INODE64", symbol)
	default:
		return fmt.Sprintf("#[link_name = %q]", symbol)
	}
}

func linkAttribute(path string) string {
	name := path[strings.LastIndex(path, "/")+1:]
	if strings.Contains(path, ".framework/") {
		return fmt.Sprintf("#[link(name = %q, kind = \"framework\")]", name)
	}
	name, _, _ = strings.Cut(strings.TrimPrefix(name, "lib"), ".")
	return fmt.Sprintf("#[link(name = %q)]", name)
}

func Linkname(comment string) ([]string, bool) {
	rest, ok := strings.CutPrefix(comment, "//go:linkname ")
	if !ok {
		rest, ok = strings.CutPrefix(comment, "//go:linknamestd ")
	}
	return strings.Fields(rest), ok
}

func LinknameTarget(comment, name string) (string, bool) {
	args, ok := Linkname(comment)
	if !ok || len(args) != 2 || args[0] != name {
		return "", false
	}
	return args[1], true
}

// linkedCall is the body of a function declared without one whose
// //go:linkname directive names another function or method of its own
// package or of one it imports (go/types' badlinkname_Checker_infer is
// (*Checker).infer): a call of that. "" when there is none.
func (e *Emitter) linkedCall(d *ast.FuncDecl, args []string) string {
	if d.Doc == nil {
		return ""
	}
	for _, c := range d.Doc.List {
		target, ok := LinknameTarget(c.Text, d.Name.Name)
		if !ok || target == e.pkg.Path()+"."+d.Name.Name {
			continue
		}
		slash := strings.LastIndex(target, "/")
		dot := strings.Index(target[slash+1:], ".")
		if dot < 0 {
			return ""
		}
		// The package: this one, or one it imports, whose crate declares
		// every function pub.
		pkg := e.pkg
		if path := target[:slash+1+dot]; path != e.pkg.Path() {
			if NativePackage(path) {
				// The runtime's module implements it, for this package.
				return ""
			}
			pkg = nil
			for _, imp := range e.pkg.Imports() {
				if imp.Path() == path {
					pkg = imp
				}
			}
			if pkg == nil {
				return ""
			}
		}
		sym := target[slash+1+dot+1:]
		if i := strings.LastIndex(sym, "."); i >= 0 {
			// A method: (*T).m or T.m.
			recv := strings.Trim(sym[:i], "(*)")
			tn, ok := pkg.Scope().Lookup(recv).(*types.TypeName)
			if !ok {
				return ""
			}
			return fmt.Sprintf("%s::%s(%s)", e.objName(tn), memberIdent(sym[i+1:]), strings.Join(args, ", "))
		}
		if fn, ok := pkg.Scope().Lookup(sym).(*types.Func); ok {
			declared := e.facts.Types.Defs[d.Name].Type().(*types.Signature)
			linked := fn.Type().(*types.Signature)
			for i := range args {
				if i < linked.Params().Len() && e.paramType(declared, i) != e.paramType(linked, i) {
					args[i] = e.linkedValue(args[i], declared.Params().At(i).Type(), linked.Params().At(i).Type(), e.paramType(linked, i))
				}
			}
			call := fmt.Sprintf("%s(%s)", e.objName(fn), strings.Join(args, ", "))
			return e.linkedResults(call, linked.Results(), declared.Results())
		}
		return ""
	}
	return ""
}

func (e *Emitter) linkedValue(v string, from, to types.Type, rust string) string {
	if isInterface(from) && isInterface(to) {
		return e.convertValue(v, from, to)
	}
	return "gort::go::reshape::<" + rust + ", _>(" + v + ")"
}

func (e *Emitter) linkedResults(call string, from, to *types.Tuple) string {
	if from.Len() != to.Len() || types.Identical(from, to) {
		return call
	}
	if from.Len() == 1 {
		return e.linkedValue(call, from.At(0).Type(), to.At(0).Type(), e.rustType(to.At(0).Type()))
	}
	var names, values []string
	for i := range from.Len() {
		n := fmt.Sprintf("r%d_", i)
		names = append(names, n)
		if !types.Identical(from.At(i).Type(), to.At(i).Type()) {
			n = e.linkedValue(n, from.At(i).Type(), to.At(i).Type(), e.rustType(to.At(i).Type()))
		}
		values = append(values, n)
	}
	return fmt.Sprintf("let (%s) = %s;\n    (%s)", strings.Join(names, ", "), call, strings.Join(values, ", "))
}

// nativeModule is the runtime module of a package's natives.
func nativeModule(path string) string {
	return strings.NewReplacer("/", "_", ".", "_").Replace(path)
}

// ---- Declarations of types, variables and constants (3.1).

func (e *Emitter) genDecl(d *ast.GenDecl) (string, string) {
	var b, support strings.Builder
	for _, s := range d.Specs {
		switch s := s.(type) {
		case *ast.TypeSpec:
			decl, extra := e.typeSpec(s)
			b.WriteString(decl)
			support.WriteString(extra)
		case *ast.ValueSpec:
			if d.Tok == token.CONST {
				b.WriteString(e.constSpec(s, d))
			} else {
				b.WriteString(e.globalVarSpec(s, d))
			}
		case *ast.ImportSpec:
		}
	}
	if d.Rparen.IsValid() && d.Tok != token.IMPORT {
		b.WriteString(commentMark(d.Rparen))
	}
	return b.String(), support.String()
}

// typeSpec declares a named type: a struct, a newtype, or for an
// interface the trait its values' methods are called through.
func (e *Emitter) typeSpec(s *ast.TypeSpec) (string, string) {
	if s.Name.Name == "_" {
		// Nothing can name a type named _: Go checks it and drops it.
		return "", ""
	}
	obj := e.facts.Types.Defs[s.Name].(*types.TypeName)
	doc := docMark(s.Pos()) + trailingAboveMark(s.Pos(), s.End())
	if obj.IsAlias() {
		return fmt.Sprintf("%spub type %s%s = %s;\n\n", doc, e.objName(obj), aliasParams(obj.Type()), e.rustType(obj.Type())), ""
	}
	named := obj.Type().(*types.Named)
	name := e.objName(obj)
	// A generic type is declared without bounds; its impls carry them.
	tparams := typeArgsOf(named)
	base := runtimeStruct(named)
	switch u := named.Underlying().(type) {
	case *types.Struct:
		if base == nil {
			decl, support := e.structDecl(name, tparams, u, named, s.Type)
			return doc + decl, support
		}
	case *types.Interface:
		decl, support := e.interfaceDecl(name, u, named, s.Type)
		return doc + decl, support
	}
	u := named.Underlying()
	flags := ""
	if types.Comparable(u) {
		flags += ", compare"
	}
	if b, ok := u.(*types.Basic); ok && b.Info()&types.IsOrdered != 0 {
		flags += ", order"
	}
	switch u := u.(type) {
	case *types.Array:
		flags += ", array"
	case *types.Slice:
		flags += ", seq"
	case *types.Pointer:
		if _, ok := u.Elem().Underlying().(*types.Array); ok {
			flags += ", seq"
		}
	}
	if b, ok := u.(*types.Basic); ok {
		switch {
		case b.Info()&types.IsNumeric != 0:
			flags += ", number"
			if b.Info()&types.IsInteger != 0 {
				flags += ", integer"
			}
		case b.Info()&types.IsString != 0:
			flags += ", add"
		}
	}
	inner := e.rustType(u)
	if b, ok := u.(*types.Basic); ok {
		inner = basicType(b)
	}
	if base != nil {
		inner = e.rustType(base)
	}
	marker, marked := "", ""
	if newtypeMarked(named) {
		// A type parameter the underlying type leaves unused, as in
		// type ID[T any] int, is held by a marker.
		marker = fmt.Sprintf(", pub std::marker::PhantomData<fn() -> (%s,)>", strings.Trim(tparams, "<>"))
		marked = " marked"
	}
	decl := fmt.Sprintf("%s#[derive(Clone, Copy)]\n#[repr(transparent)]\npub struct %s%s(pub %s%s);\n\n", doc, name, tparams, inner, marker)
	support := fmt.Sprintf("go_metadata! {\n    newtype %s%s(%s, %s)\n    %s%s => %s;\n%s}\n\n",
		e.metadataName(named), marked, e.metadataHeader(named), kindOf(named), inner, flags, e.typeParts(named), e.goTypeImpls(named))
	return decl, support
}

// newtypeMarked reports a generic defined type, not a struct, whose
// underlying type leaves one of its type parameters unused: its newtype
// holds a PhantomData marker beside the value (4.8).
func newtypeMarked(named *types.Named) bool {
	for _, tp := range facts.TypeParamsOf(named) {
		if !mentionsType(named.Origin().Underlying(), tp, map[types.Type]bool{}) {
			return true
		}
	}
	return false
}

// typeArgsOf is a generic type's own parameters as arguments: <T, U>.
// turbofish names a generic function's own type parameters, ::<T, U>,
// for a path to the function inside its body.
func turbofish(tps *types.TypeParamList) string {
	if tps == nil || tps.Len() == 0 {
		return ""
	}
	var names []string
	for i := 0; i < tps.Len(); i++ {
		names = append(names, tparamName(tps.At(i)))
	}
	return "::<" + strings.Join(names, ", ") + ">"
}

// frameName is a function's or method's full name, as a deferred call
// names it for recover: (*pkg/path.T).M.
func frameName(f *types.Func) string { return f.Origin().FullName() }

func typeArgsOf(n *types.Named) string {
	tps := facts.TypeParamsOf(n)
	if len(tps) == 0 {
		return ""
	}
	var names []string
	for _, tp := range tps {
		names = append(names, tparamName(tp))
	}
	return "<" + strings.Join(names, ", ") + ">"
}

// structDecl declares a struct with plain fields; Clone is Go's copy.
// Its fields are laid out in order, as Go lays them out, so a pointer
// converts to a pointer to another struct type with the same fields
// (translation_rules.md 4.8).
func (e *Emitter) structDecl(name, tparams string, st *types.Struct, named *types.Named, syntax ast.Expr) (string, string) {
	var b strings.Builder
	fmt.Fprintf(&b, "#[derive(Clone, Copy)]\n#[repr(C)]\npub struct %s%s {\n", name, tparams)
	var fields strings.Builder
	declared := fieldSyntax(syntax, st.NumFields())
	for i := 0; i < st.NumFields(); i++ {
		f := st.Field(i)
		fname := fieldIdent(st, i)
		fields.WriteString(e.fieldRow(named, st, i))
		if declared[i] != nil && (i == 0 || declared[i-1] != declared[i]) {
			b.WriteString(docMark(declared[i].Pos()))
		}
		fmt.Fprintf(&b, "    pub %s: %s,\n", fname, e.rustType(f.Type()))
		if declared[i] != nil && (i == st.NumFields()-1 || declared[i+1] != declared[i]) {
			b.WriteString(trailingMark(declared[i].Pos(), declared[i].End()))
		}
	}
	if body, ok := ast.Unparen(syntax).(*ast.StructType); ok {
		b.WriteString(commentMark(body.Fields.Closing))
	}
	marker := ""
	if unused := unusedTypeParams(named, st); len(unused) > 0 {
		// Rust requires a struct to use its type parameters: a marker
		// that takes no space uses the ones no field does.
		typ := "std::marker::PhantomData<fn() -> (" + strings.Join(unused, ", ") + ",)>"
		marker = fmt.Sprintf(" [marker %s: %s]", phantomField, typ)
		fmt.Fprintf(&b, "    pub %s: %s,\n", phantomField, typ)
	}
	b.WriteString("}\n\n")
	support := fmt.Sprintf("go_metadata! {\n    struct %s(%s)%s {\n%s    }\n%s}\n\n",
		e.metadataName(named), e.metadataHeader(named), marker, fields.String(), e.goTypeImpls(named))
	return b.String(), support
}

func fieldSyntax(syntax ast.Expr, fields int) []*ast.Field {
	declared := make([]*ast.Field, 0, fields)
	if body, ok := ast.Unparen(syntax).(*ast.StructType); ok {
		for _, f := range body.Fields.List {
			for range max(1, len(f.Names)) {
				declared = append(declared, f)
			}
		}
	}
	if len(declared) != fields {
		return make([]*ast.Field, fields)
	}
	return declared
}

func methodSyntax(syntax ast.Expr) map[string]*ast.Field {
	declared := map[string]*ast.Field{}
	if body, ok := ast.Unparen(syntax).(*ast.InterfaceType); ok {
		for _, f := range body.Methods.List {
			for _, name := range f.Names {
				declared[name.Name] = f
			}
		}
	}
	return declared
}

const phantomField = "_types_"

// unusedTypeParams are a generic struct's type parameters that none of
// its fields' types mentions.
func unusedTypeParams(named *types.Named, st *types.Struct) []string {
	if named == nil {
		return nil
	}
	var out []string
	for _, tp := range facts.TypeParamsOf(named) {
		used := false
		for j := 0; j < st.NumFields() && !used; j++ {
			used = mentionsType(st.Field(j).Type(), tp, map[types.Type]bool{})
		}
		if !used {
			out = append(out, tparamName(tp))
		}
	}
	return out
}

func aliasParams(t types.Type) string {
	alias, ok := t.(*types.Alias)
	if !ok {
		return ""
	}
	var names []string
	for tp := range alias.TypeParams().TypeParams() {
		if mentionsType(alias.Rhs(), tp, map[types.Type]bool{}) {
			names = append(names, tparamName(tp))
		}
	}
	if len(names) == 0 {
		return ""
	}
	return "<" + strings.Join(names, ", ") + ">"
}

// mentionsType reports whether a type is or contains another.
func mentionsType(t, in types.Type, seen map[types.Type]bool) bool {
	if types.Identical(t, in) {
		return true
	}
	if seen[t] {
		return false
	}
	seen[t] = true
	switch t := types.Unalias(t).(type) {
	case *types.Pointer:
		return mentionsType(t.Elem(), in, seen)
	case *types.Slice:
		return mentionsType(t.Elem(), in, seen)
	case *types.Array:
		return mentionsType(t.Elem(), in, seen)
	case *types.Chan:
		return mentionsType(t.Elem(), in, seen)
	case *types.Map:
		return mentionsType(t.Key(), in, seen) || mentionsType(t.Elem(), in, seen)
	case *types.Struct:
		for i := 0; i < t.NumFields(); i++ {
			if mentionsType(t.Field(i).Type(), in, seen) {
				return true
			}
		}
	case *types.Signature:
		for _, tup := range []*types.Tuple{t.Params(), t.Results()} {
			for i := 0; i < tup.Len(); i++ {
				if mentionsType(tup.At(i).Type(), in, seen) {
					return true
				}
			}
		}
	case *types.Named:
		for i := 0; i < t.TypeArgs().Len(); i++ {
			if mentionsType(t.TypeArgs().At(i), in, seen) {
				return true
			}
		}
	case *types.Interface:
		if ifaceShaped(t) {
			for m := range t.Methods() {
				if mentionsType(m.Type(), in, seen) {
					return true
				}
			}
		}
	}
	return false
}

// fieldStep selects field i of a value of type t, whose underlying type
// is st: through the newtype for a type defined from one of the
// runtime's structs.
func fieldStep(t types.Type, st *types.Struct, i int) string {
	if runtimeStruct(t) != nil {
		return ".0." + fieldIdent(st, i)
	}
	return "." + fieldIdent(st, i)
}

// fieldIdent is a struct field's Rust name: blank fields are numbered.
func fieldIdent(st *types.Struct, i int) string {
	f := st.Field(i)
	if f.Name() == "_" {
		return fmt.Sprintf("_blank%d_", i)
	}
	return memberIdent(f.Name())
}

// interfaceDecl declares a named interface type: a newtype of its values'
// form (NonEmpty, or Iface for an interface without methods), its
// descriptor, and its methods, each an associated function that calls
// the method of the value's dynamic type through the value's itab, at
// the method's place in the interface's method set (4.6). An embedded
// interface's methods are the embedding interface's own.
func (e *Emitter) interfaceDecl(name string, it *types.Interface, named *types.Named, syntax ast.Expr) (string, string) {
	var b, support strings.Builder
	args, tparams := typeArgsOf(named), e.typeParams(facts.TypeParamsOf(named))
	descName, pkgPath := e.descriptorName(named), descriptorPkgPath(named)
	// An interface with methods holds an itab (NonEmpty), as gc's iface
	// does; an empty one holds the dynamic type (Iface).
	inner := "Iface"
	if it.NumMethods() > 0 {
		inner = "NonEmpty"
	}
	if args == "" {
		fmt.Fprintf(&b, "#[repr(transparent)]\npub struct %s(pub %s);\n", name, inner)
	} else {
		// The type parameters appear only in the methods' signatures.
		fmt.Fprintf(&b, "#[repr(transparent)]\npub struct %s%s(pub %s, pub std::marker::PhantomData<fn() -> (%s,)>);\n",
			name, args, inner, strings.TrimSuffix(strings.TrimPrefix(args, "<"), ">"))
	}
	fmt.Fprintf(&support, "go_metadata! {\n    interface %s(%s, %q, %s) {\n", e.metadataName(named), descName, pkgPath, inner)
	ms := sortedMethods(it)
	for _, m := range ms {
		fmt.Fprintf(&support, "        %q => gort::Func<%s>,\n", dynamicKey(m), e.fnTraitType(m.Type().(*types.Signature)))
	}
	support.WriteString("    }\n}\n\n")
	if it.NumMethods() == 0 {
		return b.String() + "\n", support.String()
	}
	fmt.Fprintf(&b, "impl%s %s%s {\n", tparams, name, args)
	declared := methodSyntax(syntax)
	for i := 0; i < it.NumMethods(); i++ {
		m := it.Method(i)
		sig := m.Type().(*types.Signature)
		if f := declared[m.Name()]; f != nil && (m.Exported() || m.Pkg() == e.pkg) {
			b.WriteString(docMark(f.Pos()) + trailingAboveMark(f.Pos(), f.End()))
		}
		var ps, as, ts []string
		for j := 0; j < sig.Params().Len(); j++ {
			p := fmt.Sprintf("a%d_", j)
			ts = append(ts, e.paramType(sig, j))
			ps = append(ps, p+": "+ts[j])
			as = append(as, p)
		}
		res := e.tupleType(sig.Results())
		head := fmt.Sprintf("pub fn %s(this_: &NonEmpty%s)", methodIdent(m, ms), prefixComma(ps))
		if res != "()" {
			head += " -> " + res
		}
		// The method's index in the interface's sorted method set, which
		// its itabs follow.
		fmt.Fprintf(&b, "    %s {\n        let f_ = this_.method::<fn(gort::Receiver%s) -> %s>(%d);\n        f_(this_.receiver()%s)\n    }\n",
			head, prefixComma(ts), res, methodIndex(ms, m), prefixComma(as))
	}
	if body, ok := ast.Unparen(syntax).(*ast.InterfaceType); ok {
		b.WriteString(commentMark(body.Methods.Closing))
	}
	b.WriteString("}\n\n")
	return b.String(), support.String()
}

// shapeIfaceDecl declares an unnamed interface type's newtype (anonIface)
// of NonEmpty: generic over its methods' parameter and result types, T0,
// T1, ... in ifaceArgs' order, its descriptor named as reflect spells it
// from its methods' function types, and its methods keyed by name, as
// the types are the instance's. Its methods are associated functions
// that call through the value's itab, as a named interface's are.
func shapeIfaceDecl(name string, it *types.Interface) string {
	var keys, names, ftypes, tps, calls []string
	ms := sortedMethods(it)
	for k, m := range ms {
		keys = append(keys, fmt.Sprintf("%q", keyID(m)))
		n := m.Name()
		if !m.Exported() && m.Pkg() != nil {
			// An unexported method by its package's name, as reflect
			// spells it.
			n = m.Pkg().Name() + "." + n
		}
		names = append(names, fmt.Sprintf("%q", n))
		sig := m.Type().(*types.Signature)
		var ps, rs []string
		for i := 0; i < sig.Params().Len(); i++ {
			p := fmt.Sprintf("T%d", len(tps))
			tps = append(tps, p)
			if sig.Variadic() && i == sig.Params().Len()-1 {
				p = "Variadic<" + p + ">"
			}
			ps = append(ps, p)
		}
		for i := 0; i < sig.Results().Len(); i++ {
			rs = append(rs, fmt.Sprintf("T%d", len(tps)))
			tps = append(tps, rs[len(rs)-1])
		}
		res := "()"
		switch len(rs) {
		case 1:
			res = rs[0]
		default:
			if len(rs) > 1 {
				res = "(" + strings.Join(rs, ", ") + ")"
			}
		}
		f := "dyn Fn(" + strings.Join(ps, ", ") + ")"
		if res != "()" {
			f += " -> " + res
		}
		ftypes = append(ftypes, "<gort::Func<"+f+" + Send + Sync> as GoType>::go_type")
		// The method, called through the value's itab at its place in the
		// method set, as a named interface's are (interfaceDecl).
		var params, as []string
		for i, p := range ps {
			params = append(params, fmt.Sprintf("a%d_: %s", i, p))
			as = append(as, fmt.Sprintf("a%d_", i))
		}
		head := fmt.Sprintf("pub fn %s(this_: &NonEmpty%s)", methodIdent(m, ms), prefixComma(params))
		if res != "()" {
			head += " -> " + res
		}
		calls = append(calls, fmt.Sprintf("    %s {\n        let f_ = this_.method::<fn(gort::Receiver%s) -> %s>(%d);\n        f_(this_.receiver()%s)\n    }\n",
			head, prefixComma(ps), res, k, prefixComma(as)))
	}
	var b strings.Builder
	args, bounds := "", ""
	if len(tps) == 0 {
		fmt.Fprintf(&b, "#[repr(transparent)]\npub struct %s(pub NonEmpty);\ngo_interface!(%s: NonEmpty);\n", name, name)
	} else {
		args = "<" + strings.Join(tps, ", ") + ">"
		bounds = "<" + strings.Join(tps, ": GoValue, ") + ": GoValue>"
		fmt.Fprintf(&b, "#[repr(transparent)]\npub struct %s%s(pub NonEmpty, pub std::marker::PhantomData<fn() -> (%s,)>);\ngo_interface!(%s%s: NonEmpty);\n",
			name, args, strings.Join(tps, ", "), name, args)
	}
	fmt.Fprintf(&b, "impl%s GoType for %s%s {\n    fn go_type() -> &'static gort::Type {\n        gort::describe_method_set::<Self>(&[%s], &[%s], || vec![%s])\n    }\n}\n",
		bounds, name, args, strings.Join(names, ", "), strings.Join(keys, ", "), strings.Join(ftypes, ", "))
	fmt.Fprintf(&b, "impl%s %s%s {\n%s}\n\n", bounds, name, args, strings.Join(calls, ""))
	return b.String()
}

// methodIndex is m's index among an interface's methods sorted by key,
// the order of its descriptor's imethods and of its itabs' Fun.
func methodIndex(sorted []*types.Func, m *types.Func) int {
	for i, s := range sorted {
		if dynamicKey(s) == dynamicKey(m) {
			return i
		}
	}
	panic("rules: an interface method not in its method set: " + m.Name())
}

// sortedMethods is an interface's methods sorted by key, the order of
// its descriptor's imethods (interfaceDecl).
func sortedMethods(it *types.Interface) []*types.Func {
	ms := make([]*types.Func, it.NumMethods())
	for i := range ms {
		ms[i] = it.Method(i)
	}
	sortMethods(ms)
	return ms
}

func sortMethods(ms []*types.Func) {
	sort.Slice(ms, func(i, j int) bool { return strconv.Quote(dynamicKey(ms[i])) < strconv.Quote(dynamicKey(ms[j])) })
}

// methodIdent names method m of a method set sorted by key. Unexported
// methods of two packages may share a name in one set: they are numbered.
func methodIdent(m *types.Func, set []*types.Func) string {
	var same []*types.Func
	for _, o := range set {
		if o.Name() == m.Name() {
			same = append(same, o)
		}
	}
	if len(same) == 1 {
		return memberIdent(m.Name())
	}
	return memberIdent(fmt.Sprintf("%s·%d", m.Name(), methodIndex(same, m)))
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
	items := false
	for i, n := range s.Names {
		if n.Name == "_" {
			continue
		}
		c := e.facts.Types.Defs[n].(*types.Const)
		t := c.Type()
		if bt, ok := t.(*types.Basic); ok && bt.Info()&types.IsUntyped != 0 {
			t = types.Default(t)
			if c.Val().Kind() == constant.Int && !fitsInt64(c.Val()) {
				// Too large for int: every use has another type, and
				// is written as a value.
				fmt.Fprintf(&b, "// const %s = %s (used as a value of the type each use needs)\n", n.Name, c.Val().ExactString())
				continue
			}
		}
		value := e.constValue(c.Val(), t)
		if i < len(s.Values) {
			value = e.constAs(s.Values[i], c.Val(), t)
		}
		fmt.Fprintf(&b, "pub const %s: %s = %s;\n", ident(n.Name), e.rustType(t), bare(unsuffixed(value, t)))
		items = true
	}
	if !items {
		return b.String()
	}
	return docMark(s.Pos()) + b.String() + trailingMark(s.Pos(), s.End())
}

// embeddedValue is the value of a package variable that gc's //go:embed
// fills in, from the //go2rust:embed directive the translator writes in
// its place after copying the files into the crate, under embed/: a
// string or []byte of the file, or an embed.FS of the entries the
// directive lists, a directory's with a trailing slash and no data
// (translation_rules.md 3.1). The files are the crate's, include_bytes!.
func (e *Emitter) embeddedValue(s *ast.ValueSpec, t types.Type) (string, bool) {
	var names []string
	found := false
	if s.Doc != nil {
		for _, c := range s.Doc.List {
			if rest, ok := strings.CutPrefix(c.Text, "//go2rust:embed "); ok {
				names, found = strings.Fields(rest), true
			}
		}
	}
	if !found || len(names) == 0 {
		return "", false
	}
	file := func(name string) string {
		return "include_bytes!(" + rustStrLit("embed/"+name) + ")"
	}
	switch u := t.Underlying().(type) {
	case *types.Basic:
		return e.wrap("GoString::lit_bytes("+file(names[0])+")", t), true
	case *types.Slice:
		bytes := file(names[0]) + ".to_vec()"
		if isNewtype(u.Elem()) {
			bytes = file(names[0]) + ".iter().map(|b| " + e.wrap("*b", u.Elem()) + ").collect::<Vec<_>>()"
		}
		return e.wrap("gort::Slice::from("+bytes+")", t), true
	case *types.Struct:
		// embed.FS{files: &[]file{{name: …, data: …}, …}}.
		fi := fieldIndex(u, "files")
		if fi < 0 {
			break
		}
		fileT := u.Field(fi).Type().(*types.Pointer).Elem().(*types.Slice).Elem()
		fst := fileT.Underlying().(*types.Struct)
		var elems []string
		for _, name := range names {
			data := "GoString::new()"
			if !strings.HasSuffix(name, "/") {
				data = "GoString::lit_bytes(" + file(name) + ")"
			}
			elems = append(elems, fmt.Sprintf("%s { %s: %s, %s: %s, ..Zero::zero() }",
				e.rustType(fileT), fieldIdent(fst, fieldIndex(fst, "name")), goStringLit(name), fieldIdent(fst, fieldIndex(fst, "data")), data))
		}
		return fmt.Sprintf("%s { %s: Ptr::new(gort::Slice::from(vec![%s])), ..Zero::zero() }", e.rustType(t), fieldIdent(u, fi), strings.Join(elems, ", ")), true
	}
	return unsupported("//go:embed into this type", s), true
}

// fieldIndex is the index of a struct's field of this name, or -1.
func fieldIndex(st *types.Struct, name string) int {
	for i := 0; i < st.NumFields(); i++ {
		if st.Field(i).Name() == name {
			return i
		}
	}
	return -1
}

func importedPointer(s *ast.ValueSpec, v *types.Var) string {
	if s.Doc == nil || !isUnsafePointer(v.Type()) {
		return ""
	}
	for _, c := range s.Doc.List {
		rest, ok := strings.CutPrefix(c.Text, "//go:cgo_import_dynamic ")
		f := strings.Fields(rest)
		if !ok || len(f) != 3 || f[0] != v.Pkg().Name()+"."+v.Name() {
			continue
		}
		symbol, _, _ := strings.Cut(f[1], "%")
		return fmt.Sprintf(`{
            %s
            extern "system" {
                #[link_name = %q]
                fn imported_();
            }
            UPtr::from_addr(imported_ as *const () as usize)
        }`, linkAttribute(strings.Trim(f[2], `"`)), symbol)
	}
	return ""
}

// globalVarSpec declares package variables. Each is shared (1.2): a
// Global, whose Ptr is made on first use. Initialization order is the
// package initializer's job, which assigns them in Go's order.
func (e *Emitter) globalVarSpec(s *ast.ValueSpec, d *ast.GenDecl) string {
	var b strings.Builder
	b.WriteString(docMark(s.Pos()) + trailingAboveMark(s.Pos(), s.End()))
	for _, n := range s.Names {
		if n.Name == "_" {
			continue
		}
		v := e.facts.Types.Defs[n].(*types.Var)
		t := e.rustType(v.Type())
		first := ""
		if value, ok := e.embeddedValue(s, v.Type()); ok {
			first = value
		}
		if value := importedPointer(s, v); value != "" {
			first = value
		}
		if runtimeVariable(v) {
			first = fmt.Sprintf("gort::native::%s::%s()", nativeModule(e.pkg.Path()), ident(n.Name))
		}
		made := "Global::new()"
		if first != "" {
			made = "Global::with(|| " + first + ")"
		}
		if value := e.linkedVariable(s, v); value != "" {
			made = "Global::linked(|| " + value + ")"
		}
		fmt.Fprintf(&b, "pub static %s: Global<%s> = %s;\n", ident(n.Name), t, made)
	}
	// The variables' initializer, which the package initializer calls in
	// Go's order. It is written here, in the file that declares the
	// variables, with that file's imports.
	// var a, b = 1, 2 has an initializer for each variable; var a, b = f()
	// one for both.
	for _, in := range e.facts.Types.InitOrder {
		declared := false
		for _, n := range s.Names {
			declared = declared || (len(in.Lhs) > 0 && in.Lhs[0] == e.facts.Types.Defs[n])
		}
		if declared {
			fmt.Fprintf(&b, "pub(crate) fn %s() {\n%s}\n", e.initializerName(in), e.initializer(in))
		}
	}
	return b.String() + "\n"
}

// constValue writes a constant of a type.
func (e *Emitter) constValue(v constant.Value, t types.Type) string {
	if tp, ok := types.Unalias(t).(*types.TypeParam); ok {
		if c := coreType(tp); c != nil {
			return e.wrap(e.operandConst(v, c), t)
		}
		return fmt.Sprintf("<%s as GoNum>::%s", e.rustType(t), unionConst(v))
	}
	if isNewtype(t) {
		return e.wrap(unsuffixed(e.operandConst(v, core(t)), core(t)), t)
	}
	return e.operandConst(v, t)
}

// unionConst makes a number of a union type from a constant's exact value:
// rounded once, to the type argument, as Go rounds it. A float32's value is
// given beside the float64 where rounding that to a float32 would not give
// it.
func unionConst(v constant.Value) string {
	if i := constant.ToInt(v); i.Kind() == constant.Int {
		if n, exact := constant.Int64Val(i); exact {
			return fmt.Sprintf("from_i64(%di64)", n)
		}
		if n, exact := constant.Uint64Val(i); exact {
			return fmt.Sprintf("from_u64(%du64)", n)
		}
	}
	re, _ := constant.Float64Val(constant.Real(v))
	im, _ := constant.Float64Val(constant.Imag(v))
	re32, _ := constant.Float32Val(constant.Real(v))
	im32, _ := constant.Float32Val(constant.Imag(v))
	wide := fmt.Sprintf("C128::new(%s, %s)", fmtFloat(re), fmtFloat(im))
	switch {
	case float32(re) != re32 || float32(im) != im32:
		return fmt.Sprintf("from_constant(%s, C64::new(%s, %s))", wide, fmtFloat32(re32), fmtFloat32(im32))
	case constant.Sign(constant.Imag(v)) != 0:
		return "from_c128(" + wide + ")"
	}
	return "from_f64(" + fmtFloat(re) + ")"
}

// operandConst writes a constant as the operand of a built-in operation,
// without its type's newtype.
func (e *Emitter) operandConst(v constant.Value, t types.Type) string {
	b, ok := core(t).(*types.Basic)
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
		if b.Kind() == types.Complex64 {
			return fmt.Sprintf("%s::new(%s, %s)", basicType(b), fmtFloat32(float32(re)), fmtFloat32(float32(im)))
		}
		return fmt.Sprintf("%s::new(%s, %s)", basicType(b), fmtFloat(re), fmtFloat(im))
	}
	return unsupported("constant", v)
}

// fitsInt64 reports an integer constant that int holds.
func fitsInt64(v constant.Value) bool {
	_, exact := constant.Int64Val(v)
	return exact
}

func (e *Emitter) linkedVariable(s *ast.ValueSpec, v *types.Var) string {
	if s.Doc == nil {
		return ""
	}
	for _, c := range s.Doc.List {
		target, ok := LinknameTarget(c.Text, v.Name())
		slash := strings.LastIndex(target, "/")
		dot := strings.Index(target[slash+1:], ".")
		if !ok || dot < 0 {
			continue
		}
		path, name := target[:slash+1+dot], target[slash+1+dot+1:]
		held := "gort::go::reshape::<Ptr<" + e.rustType(v.Type()) + ">, _>"
		if NativePackage(path) {
			return fmt.Sprintf("%s(gort::native::%s::%s())", held, nativeModule(path), ident(name))
		}
		for _, imported := range e.pkg.Imports() {
			if linked, ok := imported.Scope().Lookup(name).(*types.Var); ok && imported.Path() == path {
				return fmt.Sprintf("%s(*%s)", held, e.objName(linked))
			}
		}
	}
	return ""
}

func runtimeVariable(v *types.Var) bool {
	switch v.Pkg().Path() + "." + v.Name() {
	case "os.executablePath", "internal/syscall/windows.CanUseLongPaths", "internal/runtime/maps.errNilAssign":
		return true
	}
	return false
}

func NativePackage(path string) bool {
	switch path {
	case "runtime", "sync", "internal/sync", "sync/atomic", "unique",
		"internal/runtime/atomic", "internal/runtime/exithook", "internal/runtime/sys",
		"internal/runtime/syscall/linux":
		return true
	}
	return false
}
