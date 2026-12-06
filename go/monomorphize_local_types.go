package main

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"sort"
)

// A type declared inside a function can't be named at package level, where
// the copies of generic declarations are written. Before this, one such
// type argument anywhere in a program made the whole rewrite give up: every
// generic call of the program then went to the Rust generics or to the
// stdlib stubs, including calls that had nothing to do with the local type
// (#595, #594).
//
// A local type that only refers to package-level names is moved to package
// level instead, under a name nothing else in the package uses. A Go local
// type is one type however often its function runs, and it has no methods,
// so moving it does not change what the program does. Its declaration
// statement is dropped from the function, and every reference to it is
// written with the new name. %T still prints the name the program gave it.
//
// A local type is left where it is when it refers to something declared in
// its function, such as a constant used as an array length or another local
// type that can't move, or when its function is generic. The rewrite then
// gives up as before.

type localTypeHoist struct {
	obj  *types.TypeName
	spec *ast.TypeSpec
	fn   *ast.FuncDecl
	file *ast.File
	name string
}

// planLocalTypeHoists picks the local types used as type arguments of the
// generic declarations this rewrite writes out, and names them.
func (m *monomorphizer) planLocalTypeHoists() {
	decls := m.localTypeDecls()
	if len(decls) == 0 {
		return
	}
	var wanted []*types.TypeName
	seen := map[*types.TypeName]bool{}
	for ident, inst := range m.info.Instances {
		if !m.owns(m.info.Uses[ident]) {
			continue
		}
		for i := 0; i < inst.TypeArgs.Len(); i++ {
			eachLocalTypeName(inst.TypeArgs.At(i), m.pkg, func(tn *types.TypeName) {
				if !seen[tn] {
					seen[tn] = true
					wanted = append(wanted, tn)
				}
			})
		}
	}
	if len(wanted) == 0 {
		return
	}

	const (
		visiting = iota + 1
		movable
		stays
	)
	state := map[*types.TypeName]int{}
	var canMove func(tn *types.TypeName) bool
	canMove = func(tn *types.TypeName) bool {
		switch state[tn] {
		case visiting, movable:
			return true
		case stays:
			return false
		}
		h := decls[tn]
		if h == nil {
			state[tn] = stays
			return false
		}
		state[tn] = visiting
		if m.localTypeCanMove(h, canMove) {
			state[tn] = movable
			return true
		}
		state[tn] = stays
		return false
	}
	for _, tn := range wanted {
		canMove(tn)
	}

	var hoists []*localTypeHoist
	for tn, st := range state {
		if st == movable {
			hoists = append(hoists, decls[tn])
		}
	}
	if len(hoists) == 0 {
		return
	}
	sort.Slice(hoists, func(i, j int) bool { return hoists[i].obj.Pos() < hoists[j].obj.Pos() })

	moving := map[*types.TypeName]bool{}
	for _, h := range hoists {
		moving[h.obj] = true
	}
	used := m.namesInUse(moving)
	embedded := m.embeddedTypeNames()
	for _, h := range hoists {
		base := h.obj.Name()
		name := base
		for n := 1; used[name]; n++ {
			name = fmt.Sprintf("%s_%d", base, n)
		}
		if name != base && embedded[h.obj] {
			// The new name would also be the name of the field that
			// embeds the type, which %#v prints and selectors use.
			return
		}
		used[name] = true
		h.name = name
	}
	m.hoisted = map[*types.TypeName]string{}
	m.hoistsByFunc = map[*ast.FuncDecl][]*localTypeHoist{}
	for _, h := range hoists {
		m.hoisted[h.obj] = h.name
		m.hoistsByFunc[h.fn] = append(m.hoistsByFunc[h.fn], h)
	}
}

// recordHoistedGoNames gives each renamed moved type the name %T prints for
// it, once the rewrite that moves it has succeeded.
func (m *monomorphizer) recordHoistedGoNames() {
	for obj, name := range m.hoisted {
		if name != obj.Name() {
			setMonoTypeGoName(m.pkg, name, obj.Name())
		}
	}
}

// embeddedTypeNames collects the types the package's structs embed, whose
// names are also the names of the embedding fields.
func (m *monomorphizer) embeddedTypeNames() map[*types.TypeName]bool {
	embedded := map[*types.TypeName]bool{}
	for _, file := range m.files {
		ast.Inspect(file, func(n ast.Node) bool {
			st, ok := n.(*ast.StructType)
			if !ok || st.Fields == nil {
				return true
			}
			for _, field := range st.Fields.List {
				if len(field.Names) > 0 {
					continue
				}
				typ := field.Type
				if star, ok := typ.(*ast.StarExpr); ok {
					typ = star.X
				}
				if ident, ok := typ.(*ast.Ident); ok {
					if tn, ok := m.info.Uses[ident].(*types.TypeName); ok {
						embedded[tn] = true
					}
				}
			}
			return true
		})
	}
	return embedded
}

// localTypeDecls finds the type declarations inside the package's functions.
func (m *monomorphizer) localTypeDecls() map[*types.TypeName]*localTypeHoist {
	decls := map[*types.TypeName]*localTypeHoist{}
	for _, file := range m.files {
		for _, decl := range file.Decls {
			fn, ok := decl.(*ast.FuncDecl)
			if !ok || fn.Body == nil {
				continue
			}
			ast.Inspect(fn.Body, func(n ast.Node) bool {
				ds, ok := n.(*ast.DeclStmt)
				if !ok {
					return true
				}
				gen, ok := ds.Decl.(*ast.GenDecl)
				if !ok || gen.Tok != token.TYPE {
					return true
				}
				for _, spec := range gen.Specs {
					ts, ok := spec.(*ast.TypeSpec)
					if !ok {
						continue
					}
					if tn, ok := m.info.Defs[ts.Name].(*types.TypeName); ok {
						decls[tn] = &localTypeHoist{obj: tn, spec: ts, fn: fn, file: file}
					}
				}
				return true
			})
		}
	}
	return decls
}

// localTypeCanMove reports whether h's declaration means the same at
// package level: its function is not generic, and every name it uses is
// declared at package level, in its file's imports, in another package, or
// is another local type that can move.
func (m *monomorphizer) localTypeCanMove(h *localTypeHoist, canMove func(*types.TypeName) bool) bool {
	if h.spec.TypeParams != nil || h.spec.Assign.IsValid() {
		return false
	}
	fnObj, ok := m.info.Defs[h.fn.Name].(*types.Func)
	if !ok {
		return false
	}
	if sig, ok := fnObj.Type().(*types.Signature); !ok || sig.TypeParams().Len() > 0 || sig.RecvTypeParams().Len() > 0 {
		return false
	}
	fileScope := m.info.Scopes[h.file]
	good := true
	ast.Inspect(h.spec.Type, func(n ast.Node) bool {
		ident, ok := n.(*ast.Ident)
		if !ok || !good {
			return good
		}
		obj := m.info.Uses[ident]
		if obj == nil {
			return true
		}
		if tn, ok := obj.(*types.TypeName); ok && isFunctionLocalTypeName(tn, m.pkg) {
			if !canMove(tn) {
				good = false
			}
			return true
		}
		if obj.Pkg() != m.pkg {
			return true
		}
		switch parent := obj.Parent(); {
		case parent == types.Universe, parent == m.pkg.Scope():
		case parent != nil && parent == fileScope:
		default:
			good = false
		}
		return true
	})
	return good
}

// namesInUse collects every name the package's files spell, other than the
// names of the types that move, so that a moved type gets a name nothing
// else can shadow or collide with.
func (m *monomorphizer) namesInUse(moving map[*types.TypeName]bool) map[string]bool {
	used := map[string]bool{}
	for _, file := range m.files {
		ast.Inspect(file, func(n ast.Node) bool {
			ident, ok := n.(*ast.Ident)
			if !ok {
				return true
			}
			obj := m.info.Uses[ident]
			if obj == nil {
				obj = m.info.Defs[ident]
			}
			if tn, ok := obj.(*types.TypeName); ok && moving[tn] {
				return true
			}
			used[ident.Name] = true
			return true
		})
	}
	for _, name := range m.pkg.Scope().Names() {
		used[name] = true
	}
	// A package-level any would shadow the predeclared one that the
	// copies write for an interface{} type argument.
	for _, name := range types.Universe.Names() {
		used[name] = true
	}
	return used
}

func isFunctionLocalTypeName(tn *types.TypeName, pkg *types.Package) bool {
	return tn != nil && tn.Pkg() == pkg && tn.Parent() != nil && tn.Parent() != pkg.Scope() && tn.Parent() != types.Universe
}

// eachLocalTypeName calls f for each type declared in a function of pkg
// that t mentions.
func eachLocalTypeName(t types.Type, pkg *types.Package, f func(*types.TypeName)) {
	seen := map[types.Type]bool{}
	var walk func(types.Type)
	walk = func(t types.Type) {
		if t == nil || seen[t] {
			return
		}
		seen[t] = true
		switch t := t.(type) {
		case *types.Alias:
			walk(types.Unalias(t))
		case *types.Named:
			if isFunctionLocalTypeName(t.Obj(), pkg) {
				f(t.Obj())
			}
			if args := t.TypeArgs(); args != nil {
				for i := 0; i < args.Len(); i++ {
					walk(args.At(i))
				}
			}
		case *types.Pointer:
			walk(t.Elem())
		case *types.Slice:
			walk(t.Elem())
		case *types.Array:
			walk(t.Elem())
		case *types.Map:
			walk(t.Key())
			walk(t.Elem())
		case *types.Chan:
			walk(t.Elem())
		case *types.Signature:
			walk(t.Params())
			walk(t.Results())
		case *types.Tuple:
			if t == nil {
				return
			}
			for i := 0; i < t.Len(); i++ {
				walk(t.At(i).Type())
			}
		case *types.Struct:
			for i := 0; i < t.NumFields(); i++ {
				walk(t.Field(i).Type())
			}
		case *types.Interface:
			for i := 0; i < t.NumMethods(); i++ {
				walk(t.Method(i).Type())
			}
			for i := 0; i < t.NumEmbeddeds(); i++ {
				walk(t.EmbeddedType(i))
			}
		}
	}
	walk(t)
}

// hoistedTypeName is the name a type is written with in the copies: its
// package-level name when it was moved out of its function.
func (m *monomorphizer) hoistedTypeName(obj *types.TypeName) string {
	if name, ok := m.hoisted[obj]; ok {
		return name
	}
	return obj.Name()
}

// hoistedKey tells apart two local types that types.TypeString spells the
// same, main.point for a point declared in each of two functions.
func (m *monomorphizer) hoistedKey(t types.Type) string {
	if len(m.hoisted) == 0 {
		return ""
	}
	var key string
	eachLocalTypeOccurrence(t, m.pkg, func(tn *types.TypeName) {
		key += "@" + m.hoistedTypeName(tn)
	})
	return key
}

// eachLocalTypeOccurrence calls f for each place t mentions a type declared
// in a function of pkg, in order, so that struct{ a, b P } and
// struct{ a P; b P_1 }, two local types named P, give different sequences.
func eachLocalTypeOccurrence(t types.Type, pkg *types.Package, f func(*types.TypeName)) {
	onPath := map[types.Type]bool{}
	var walk func(types.Type)
	walk = func(t types.Type) {
		if t == nil || onPath[t] {
			return
		}
		onPath[t] = true
		defer delete(onPath, t)
		switch t := t.(type) {
		case *types.Alias:
			walk(types.Unalias(t))
		case *types.Named:
			if isFunctionLocalTypeName(t.Obj(), pkg) {
				f(t.Obj())
			}
			if args := t.TypeArgs(); args != nil {
				for i := 0; i < args.Len(); i++ {
					walk(args.At(i))
				}
			}
		case *types.Pointer:
			walk(t.Elem())
		case *types.Slice:
			walk(t.Elem())
		case *types.Array:
			walk(t.Elem())
		case *types.Map:
			walk(t.Key())
			walk(t.Elem())
		case *types.Chan:
			walk(t.Elem())
		case *types.Signature:
			walk(t.Params())
			walk(t.Results())
		case *types.Tuple:
			for i := 0; i < t.Len(); i++ {
				walk(t.At(i).Type())
			}
		case *types.Struct:
			for i := 0; i < t.NumFields(); i++ {
				walk(t.Field(i).Type())
			}
		case *types.Interface:
			for i := 0; i < t.NumMethods(); i++ {
				walk(t.Method(i).Type())
			}
			for i := 0; i < t.NumEmbeddeds(); i++ {
				walk(t.EmbeddedType(i))
			}
		}
	}
	walk(t)
}

// hoistedDecls writes the package-level declarations of the types moved out
// of fn.
func (m *monomorphizer) hoistedDecls(c *monoCopier, fn *ast.FuncDecl) []ast.Decl {
	var decls []ast.Decl
	for _, h := range m.hoistsByFunc[fn] {
		typ, ok := c.rewriteExpr(h.spec.Type)
		if !ok {
			typ = c.copyNode(h.spec.Type).(ast.Expr)
		}
		spec := &ast.TypeSpec{Name: &ast.Ident{NamePos: h.spec.Name.NamePos, Name: h.name}, Type: typ}
		decls = append(decls, &ast.GenDecl{TokPos: h.spec.Pos(), Tok: token.TYPE, Specs: []ast.Spec{spec}})
	}
	return decls
}

// rewriteStmt drops the declarations of moved types from their function.
func (c *monoCopier) rewriteStmt(s ast.Stmt) (ast.Stmt, bool) {
	if rewritten, ok := c.dropDuplicateTypeSwitchCases(s); ok {
		return rewritten, true
	}
	if len(c.m.hoisted) == 0 {
		return nil, false
	}
	ds, ok := s.(*ast.DeclStmt)
	if !ok {
		return nil, false
	}
	gen, ok := ds.Decl.(*ast.GenDecl)
	if !ok || gen.Tok != token.TYPE {
		return nil, false
	}
	var kept []ast.Spec
	moved := false
	for _, spec := range gen.Specs {
		if ts, ok := spec.(*ast.TypeSpec); ok {
			if tn, ok := c.m.info.Defs[ts.Name].(*types.TypeName); ok {
				if _, ok := c.m.hoisted[tn]; ok {
					moved = true
					continue
				}
			}
		}
		kept = append(kept, c.copyNode(spec).(ast.Spec))
	}
	if !moved {
		return nil, false
	}
	if len(kept) == 0 {
		return &ast.EmptyStmt{Semicolon: ds.Pos(), Implicit: true}, true
	}
	return &ast.DeclStmt{Decl: &ast.GenDecl{Doc: gen.Doc, TokPos: gen.TokPos, Tok: gen.Tok, Lparen: gen.Lparen, Specs: kept, Rparen: gen.Rparen}}, true
}

// dropDuplicateTypeSwitchCases copies a type switch of a generic body
// without the cases its instantiation makes duplicates: f[int]'s
// `case T:` and `case int:` are one type, which Go allows in the generic
// code, where the first case that matches is taken, and does not allow in
// the copy. A later duplicate is never taken, so it is left out, and a
// clause left with no case goes too.
func (c *monoCopier) dropDuplicateTypeSwitchCases(s ast.Stmt) (ast.Stmt, bool) {
	ts, ok := s.(*ast.TypeSwitchStmt)
	if !ok || len(c.subst) == 0 || ts.Body == nil {
		return nil, false
	}
	var seen []types.Type
	seenNil := false
	changed := false
	var clauses []ast.Stmt
	for _, stmt := range ts.Body.List {
		cc, ok := stmt.(*ast.CaseClause)
		if !ok || cc.List == nil {
			clauses = append(clauses, stmt)
			continue
		}
		var kept []ast.Expr
		for _, e := range cc.List {
			tv, ok := c.m.info.Types[e]
			if !ok || tv.Type == nil {
				kept = append(kept, e)
				continue
			}
			if tv.IsNil() {
				if seenNil {
					changed = true
					continue
				}
				seenNil = true
				kept = append(kept, e)
				continue
			}
			t := c.m.substType(tv.Type, c.subst)
			dup := false
			for _, prev := range seen {
				if types.Identical(prev, t) {
					dup = true
					break
				}
			}
			if dup {
				changed = true
				continue
			}
			seen = append(seen, t)
			kept = append(kept, e)
		}
		if len(kept) == 0 {
			changed = true
			continue
		}
		if len(kept) != len(cc.List) {
			cc = &ast.CaseClause{Case: cc.Case, List: kept, Colon: cc.Colon, Body: cc.Body}
		}
		clauses = append(clauses, cc)
	}
	if !changed {
		return nil, false
	}
	filtered := &ast.TypeSwitchStmt{
		Switch: ts.Switch,
		Init:   ts.Init,
		Assign: ts.Assign,
		Body:   &ast.BlockStmt{Lbrace: ts.Body.Lbrace, List: clauses, Rbrace: ts.Body.Rbrace},
	}
	return c.copyNode(filtered).(ast.Stmt), true
}
