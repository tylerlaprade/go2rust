package main

import (
	"bytes"
	"fmt"
	"go/ast"
	"go/parser"
	"go/printer"
	"go/token"
	"go/types"
	"os"

	"golang.org/x/tools/go/packages"
)

// A generic function of a standard-library package translated from source
// stays a Rust generic when the main package cannot copy it, as it cannot
// copy rand.N, which reads the package's globalRand. An integer type
// parameter of a Rust generic is bound by GoInteger, which a defined integer
// type, a newtype over a cell, does not implement: rand.N(3*time.Second) did
// not build (#658).
//
// Before the main package is translated, such a call with a defined integer
// type argument calls the instance of the underlying type instead, with the
// operands and the result converted:
//
//	rand.N(3 * time.Second)  ->  time.Duration(rand.N[int64](int64(3 * time.Second)))
//
// The two compute the same value when the function does no more with a value
// of the type parameter than arithmetic, comparison and conversion to a type
// that is not an interface: it cannot call a method of one, as the rewrite
// asks the constraint to have none, and the rewrite is not made when the
// function puts one anywhere else, such as into an interface, where its
// dynamic type would show, or into a call.

func genericUnderlyingDebugf(format string, args ...any) {
	if os.Getenv("GO2RUST_DEBUG_GENERIC_UNDERLYING") != "" {
		fmt.Fprintf(os.Stderr, "Note: generic call kept as it is: "+format+"\n", args...)
	}
}

// genericUnderlyingCall is one call the rewrite writes anew.
type genericUnderlyingCall struct {
	typeArgs []*types.Basic // the underlying type for each type argument
	params   []bool         // whether each argument is converted
	result   *types.Named   // the type the result is converted back to
	used     bool           // whether the call's value is used
}

// rewriteGenericUnderlyingCalls returns files with the calls above written
// anew, and their type information. ok is false when there is nothing to
// rewrite or the result does not type-check.
func rewriteGenericUnderlyingCalls(pkgPath string, files []*ast.File, fset *token.FileSet, info *types.Info, pkg *types.Package, loaded map[string]*packages.Package, isSource func(string) bool, imp types.Importer) ([]*ast.File, *TypeInfo, bool) {
	if info == nil || fset == nil || len(files) == 0 {
		return nil, nil, false
	}
	out := append([]*ast.File(nil), files...)
	changed := false
	safe := map[*types.Func]bool{}
	for i, file := range files {
		calls := map[*ast.CallExpr]*genericUnderlyingCall{}
		var stack []ast.Node
		ast.Inspect(file, func(n ast.Node) bool {
			if n == nil {
				stack = stack[:len(stack)-1]
				return false
			}
			stack = append(stack, n)
			call, ok := n.(*ast.CallExpr)
			if !ok {
				return true
			}
			plan := planGenericUnderlyingCall(call, file, info, pkg, loaded, isSource, safe)
			if plan == nil {
				return true
			}
			plan.used = true
			if len(stack) >= 2 {
				if stmt, ok := stack[len(stack)-2].(*ast.ExprStmt); ok && stmt.X == call {
					plan.used = false
				}
			}
			calls[call] = plan
			return true
		})
		if len(calls) == 0 {
			continue
		}
		var copier astCopier
		copier.rewrite = func(e ast.Expr) (ast.Expr, bool) {
			call, ok := e.(*ast.CallExpr)
			if !ok {
				return nil, false
			}
			plan, ok := calls[call]
			if !ok {
				return nil, false
			}
			return writeGenericUnderlyingCall(copier, call, plan, file, info, pkg), true
		}
		rewritten := copier.copyNode(file).(*ast.File)
		var printed bytes.Buffer
		cfg := printer.Config{Mode: printer.UseSpaces | printer.TabIndent, Tabwidth: 8}
		if err := cfg.Fprint(&printed, fset, rewritten); err != nil {
			genericUnderlyingDebugf("printing the rewrite: %v", err)
			return nil, nil, false
		}
		name := fset.Position(file.Package).Filename
		parsed, err := parser.ParseFile(fset, name, printed.Bytes(), parser.SkipObjectResolution|parser.ParseComments)
		if err != nil {
			genericUnderlyingDebugf("parsing the rewrite of %s: %v", name, err)
			return nil, nil, false
		}
		out[i] = parsed
		changed = true
	}
	if !changed {
		return nil, nil, false
	}
	ti, err := NewTypeInfoWithImporter(pkgPath, out, fset, imp)
	if err != nil || ti == nil {
		genericUnderlyingDebugf("the rewrite does not type-check: %v", err)
		return nil, nil, false
	}
	return out, ti, true
}

// planGenericUnderlyingCall returns how call is written anew, or nil when
// it is not.
func planGenericUnderlyingCall(call *ast.CallExpr, file *ast.File, info *types.Info, pkg *types.Package, loaded map[string]*packages.Package, isSource func(string) bool, safe map[*types.Func]bool) *genericUnderlyingCall {
	if call.Ellipsis.IsValid() {
		return nil
	}
	fun := unwrapParens(call.Fun)
	switch f := fun.(type) {
	case *ast.IndexExpr:
		fun = unwrapParens(f.X)
	case *ast.IndexListExpr:
		fun = unwrapParens(f.X)
	}
	sel, ok := fun.(*ast.SelectorExpr)
	if !ok {
		return nil
	}
	if _, ok := info.Uses[unwrapIdent(sel.X)].(*types.PkgName); !ok {
		return nil
	}
	fn, ok := info.Uses[sel.Sel].(*types.Func)
	if !ok || fn.Pkg() == nil || !isStdlibPackage(fn.Pkg().Path()) || !isSource(fn.Pkg().Path()) {
		return nil
	}
	if _, copied := stdlibGenericInlinePrefixes[fn.Pkg().Path()]; copied {
		return nil
	}
	inst, ok := info.Instances[sel.Sel]
	if !ok || inst.TypeArgs == nil || inst.TypeArgs.Len() == 0 {
		return nil
	}
	origin := fn.Origin()
	sig, ok := origin.Type().(*types.Signature)
	if !ok || sig.Recv() != nil || sig.TypeParams().Len() != inst.TypeArgs.Len() || sig.Results().Len() > 1 {
		return nil
	}
	plan := &genericUnderlyingCall{}
	defined := false
	for i := 0; i < inst.TypeArgs.Len(); i++ {
		arg := inst.TypeArgs.At(i)
		tp := sig.TypeParams().At(i)
		iface, ok := tp.Constraint().Underlying().(*types.Interface)
		if !ok || iface.NumMethods() != 0 {
			return nil
		}
		basic, ok := arg.Underlying().(*types.Basic)
		if !ok || basic.Info()&types.IsInteger == 0 {
			return nil
		}
		if _, isNamed := types.Unalias(arg).(*types.Named); isNamed {
			defined = true
		}
		plan.typeArgs = append(plan.typeArgs, basic)
	}
	if !defined {
		return nil
	}
	isParam := func(t types.Type) (int, bool) {
		if p, ok := types.Unalias(t).(*types.TypeParam); ok {
			for i := 0; i < sig.TypeParams().Len(); i++ {
				if sig.TypeParams().At(i) == p {
					return i, true
				}
			}
		}
		return 0, false
	}
	params := sig.Params()
	if params.Len() != len(call.Args) {
		return nil
	}
	for i := 0; i < params.Len(); i++ {
		t := params.At(i).Type()
		if _, ok := isParam(t); ok {
			plan.params = append(plan.params, true)
			continue
		}
		if mentionsTypeParam(t) {
			return nil
		}
		plan.params = append(plan.params, false)
	}
	if sig.Results().Len() == 1 {
		t := sig.Results().At(0).Type()
		if index, ok := isParam(t); ok {
			named, isNamed := types.Unalias(inst.TypeArgs.At(index)).(*types.Named)
			if isNamed {
				if _, ok := genericUnderlyingTypeExpr(named, file, info, pkg); !ok {
					return nil
				}
				plan.result = named
			}
		} else if mentionsTypeParam(t) {
			return nil
		}
	}
	if !genericFuncKeepsTypeParamValuesPlain(origin, loaded, safe) {
		return nil
	}
	return plan
}

func unwrapIdent(expr ast.Expr) *ast.Ident {
	ident, _ := unwrapParens(expr).(*ast.Ident)
	return ident
}

// mentionsTypeParam reports whether t is or contains a type parameter.
func mentionsTypeParam(t types.Type) bool {
	switch t := types.Unalias(t).(type) {
	case *types.TypeParam:
		return true
	case *types.Pointer:
		return mentionsTypeParam(t.Elem())
	case *types.Slice:
		return mentionsTypeParam(t.Elem())
	case *types.Array:
		return mentionsTypeParam(t.Elem())
	case *types.Map:
		return mentionsTypeParam(t.Key()) || mentionsTypeParam(t.Elem())
	case *types.Chan:
		return mentionsTypeParam(t.Elem())
	case *types.Signature:
		for _, tuple := range []*types.Tuple{t.Params(), t.Results()} {
			for i := 0; i < tuple.Len(); i++ {
				if mentionsTypeParam(tuple.At(i).Type()) {
					return true
				}
			}
		}
		return false
	case *types.Named:
		if args := t.TypeArgs(); args != nil {
			for i := 0; i < args.Len(); i++ {
				if mentionsTypeParam(args.At(i)) {
					return true
				}
			}
		}
		return false
	case *types.Struct, *types.Interface:
		// A struct or interface literal type is not looked into.
		return true
	}
	return false
}

// genericFuncKeepsTypeParamValuesPlain reports whether fn's body does no
// more with a value of a type parameter than arithmetic, comparison,
// conversion to a type that is not an interface, assignment to a variable
// of the type parameter, and return.
func genericFuncKeepsTypeParamValuesPlain(fn *types.Func, loaded map[string]*packages.Package, safe map[*types.Func]bool) bool {
	if ok, seen := safe[fn]; seen {
		return ok
	}
	safe[fn] = false
	pkg := loaded[fn.Pkg().Path()]
	if pkg == nil || pkg.TypesInfo == nil {
		return false
	}
	var decl *ast.FuncDecl
	for _, file := range pkg.Syntax {
		for _, d := range file.Decls {
			if fd, ok := d.(*ast.FuncDecl); ok && fd.Body != nil && pkg.TypesInfo.Defs[fd.Name] == fn {
				decl = fd
			}
		}
	}
	if decl == nil {
		genericUnderlyingDebugf("%s.%s has no Go body", fn.Pkg().Path(), fn.Name())
		return false
	}
	info := pkg.TypesInfo
	plain := true
	var stack []ast.Node
	ast.Inspect(decl.Body, func(n ast.Node) bool {
		if n == nil {
			stack = stack[:len(stack)-1]
			return false
		}
		if !plain {
			return false
		}
		stack = append(stack, n)
		expr, ok := n.(ast.Expr)
		if !ok {
			return true
		}
		if _, isParam := types.Unalias(info.TypeOf(expr)).(*types.TypeParam); !isParam {
			return true
		}
		if len(stack) < 2 || !typeParamValueUsePlain(expr, stack[len(stack)-2], info) {
			genericUnderlyingDebugf("%s.%s uses a value of its type parameter at %s", fn.Pkg().Path(), fn.Name(), pkg.Fset.Position(expr.Pos()))
			plain = false
			return false
		}
		return true
	})
	safe[fn] = plain
	return plain
}

// typeParamValueUsePlain reports whether parent uses expr, a value of a
// type parameter, in one of the ways genericFuncKeepsTypeParamValuesPlain
// allows.
func typeParamValueUsePlain(expr ast.Expr, parent ast.Node, info *types.Info) bool {
	switch p := parent.(type) {
	case *ast.ParenExpr, *ast.BinaryExpr, *ast.UnaryExpr, *ast.IncDecStmt, *ast.ReturnStmt:
		return true
	case *ast.AssignStmt:
		for _, lhs := range p.Lhs {
			if lhs == expr {
				return true
			}
		}
		for _, lhs := range p.Lhs {
			if _, ok := types.Unalias(info.TypeOf(lhs)).(*types.TypeParam); !ok {
				if id, isIdent := lhs.(*ast.Ident); !isIdent || id.Name != "_" {
					return false
				}
			}
		}
		return true
	case *ast.CallExpr:
		if p.Fun == expr {
			// A conversion to the type parameter: Int(x).
			return true
		}
		tv, ok := info.Types[p.Fun]
		if !ok || !tv.IsType() {
			return false
		}
		_, toInterface := tv.Type.Underlying().(*types.Interface)
		return !toInterface
	}
	return false
}

// genericUnderlyingTypeExpr returns an expression that names named in file:
// its name when pkg, the package being rewritten, declares it at package
// level, or pkg.Name through file's import of its package.
func genericUnderlyingTypeExpr(named *types.Named, file *ast.File, info *types.Info, pkg *types.Package) (ast.Expr, bool) {
	obj := named.Obj()
	if obj == nil || obj.Pkg() == nil || named.TypeArgs().Len() != 0 {
		return nil, false
	}
	if obj.Parent() != obj.Pkg().Scope() {
		return nil, false
	}
	if obj.Pkg() == pkg {
		return ast.NewIdent(obj.Name()), true
	}
	for _, spec := range file.Imports {
		if spec.Path == nil {
			continue
		}
		var pkgName *types.PkgName
		if spec.Name != nil {
			pkgName, _ = info.Defs[spec.Name].(*types.PkgName)
		} else {
			pkgName, _ = info.Implicits[spec].(*types.PkgName)
		}
		if pkgName != nil && pkgName.Imported() == obj.Pkg() && pkgName.Name() != "_" && pkgName.Name() != "." {
			return &ast.SelectorExpr{X: ast.NewIdent(pkgName.Name()), Sel: ast.NewIdent(obj.Name())}, true
		}
	}
	return nil, false
}

// writeGenericUnderlyingCall writes call by plan.
func writeGenericUnderlyingCall(copier astCopier, call *ast.CallExpr, plan *genericUnderlyingCall, file *ast.File, info *types.Info, pkg *types.Package) ast.Expr {
	fun := unwrapParens(call.Fun)
	switch f := fun.(type) {
	case *ast.IndexExpr:
		fun = unwrapParens(f.X)
	case *ast.IndexListExpr:
		fun = unwrapParens(f.X)
	}
	callee := copier.copyNode(fun).(ast.Expr)
	var instantiated ast.Expr
	if len(plan.typeArgs) == 1 {
		instantiated = &ast.IndexExpr{X: callee, Lbrack: call.Lparen, Index: ast.NewIdent(plan.typeArgs[0].Name()), Rbrack: call.Lparen}
	} else {
		indices := make([]ast.Expr, len(plan.typeArgs))
		for i, basic := range plan.typeArgs {
			indices[i] = ast.NewIdent(basic.Name())
		}
		instantiated = &ast.IndexListExpr{X: callee, Lbrack: call.Lparen, Indices: indices, Rbrack: call.Lparen}
	}
	args := make([]ast.Expr, len(call.Args))
	for i, arg := range call.Args {
		copied := copier.copyNode(arg).(ast.Expr)
		if plan.params[i] {
			sig := info.Types[call.Fun].Type.(*types.Signature)
			basic := sig.Params().At(i).Type().Underlying().(*types.Basic)
			copied = &ast.CallExpr{Fun: ast.NewIdent(basic.Name()), Lparen: arg.Pos(), Args: []ast.Expr{copied}, Rparen: arg.End()}
		}
		args[i] = copied
	}
	out := &ast.CallExpr{Fun: instantiated, Lparen: call.Lparen, Args: args, Rparen: call.Rparen}
	if plan.result == nil || !plan.used {
		return out
	}
	typeExpr, _ := genericUnderlyingTypeExpr(plan.result, file, info, pkg)
	return &ast.CallExpr{Fun: typeExpr, Lparen: call.Lparen, Args: []ast.Expr{out}, Rparen: call.Rparen}
}
