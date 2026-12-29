package rules

import (
	"fmt"
	"go/ast"
	"go/types"
	"hash/fnv"
	"slices"

	"go2rust/facts"
	"strings"
)

// ---- Unnamed struct and interface types: shapes (1.1).

// NativeShapes are the shapes the packages written by hand in the
// runtime (NativePackage) have in what they export, which the runtime
// declares: runtime.MemStats's BySize.
func NativeShapes() []string {
	return []string{"Struct_Size_Mallocs_Frees_5c56fa_"}
}

// ShapeHome is the package that must declare a shape, if it uses it: the
// one whose unexported names it has, which no other can write; else the
// one that imports the packages of all its fixed fields' types, as a
// crate for the shape would depend on that package. nil when there is
// none, and the shape has a crate of its own.
func ShapeHome(t types.Type) *types.Package {
	if it, ok := t.(*types.Interface); ok {
		for i := 0; i < it.NumMethods(); i++ {
			if m := it.Method(i); !m.Exported() {
				return m.Pkg()
			}
		}
		return nil
	}
	st := openStruct(t.(*types.Struct))
	var fixed []*types.Package
	for i := 0; i < st.NumFields(); i++ {
		if f := st.Field(i); !f.Exported() {
			return f.Pkg()
		}
		if fixedField(st, i) {
			fixed = append(fixed, packagesIn(st.Field(i).Type())...)
		}
	}
	fixed = slices.DeleteFunc(fixed, func(p *types.Package) bool { return NativePackage(p.Path()) })
	for _, p := range fixed {
		if !slices.ContainsFunc(fixed, func(q *types.Package) bool { return !reaches(p, q, map[*types.Package]bool{}) }) {
			return p
		}
	}
	return nil
}

// packagesIn are the packages of the named types a type is written with.
func packagesIn(t types.Type) []*types.Package {
	var ps []*types.Package
	types.TypeString(t, func(p *types.Package) string {
		ps = append(ps, p)
		return p.Path()
	})
	return ps
}

// reaches reports whether p is q or imports it, at any depth.
func reaches(p, q *types.Package, seen map[*types.Package]bool) bool {
	if p == q {
		return true
	}
	if seen[p] {
		return false
	}
	seen[p] = true
	return slices.ContainsFunc(p.Imports(), func(imp *types.Package) bool { return reaches(imp, q, seen) })
}

// ShapeCrate is the crate of a shape that no package declares, as programs
// share it: a path to take a package's place, from the shape and the
// methods it has, since a fixed field's type may have other methods on
// another target; and the text.
func ShapeCrate(t types.Type) (path, text string) {
	h := fnv.New64a()
	if it, ok := t.(*types.Interface); ok {
		h.Write([]byte(ifaceShape(it)))
	} else {
		st := openStruct(t.(*types.Struct))
		h.Write([]byte(structShape(st)))
		for i := range st.NumFields() {
			fmt.Fprint(h, " ", fixedField(st, i) && !comparableShape(st.Field(i).Type()))
		}
		for _, t := range []types.Type{st, types.NewPointer(st)} {
			for sel := range types.NewMethodSet(t).Methods() {
				fmt.Fprint(h, "\n", promotion(sel))
			}
			fmt.Fprintln(h)
		}
	}
	e := shapeEmitter()
	decl := e.shapeDecl(t)
	uses := strings.Join(methodImports(methodPackages(e.facts.Types, e.pkg, []types.Type{t})), "")
	return fmt.Sprintf("shape/%016x", h.Sum64()), crateHeader + e.prelude(decl) + uses + "\n" + decl
}

// promotion is a method of a shape and the way to it: each type on the
// path, a pointer or not, with the step to its embedded field; the
// interface at the end, if it is one; and the method's receiver.
func promotion(sel *types.Selection) string {
	m := sel.Obj().(*types.Func)
	var b strings.Builder
	t := sel.Recv()
	for _, i := range sel.Index()[:len(sel.Index())-1] {
		fmt.Fprint(&b, canonical(t))
		if p, ok := core(t).(*types.Pointer); ok {
			t = p.Elem()
		}
		st := core(t).(*types.Struct)
		fmt.Fprint(&b, fieldStep(t, st, i), " ")
		t = st.Field(i).Type()
	}
	fmt.Fprint(&b, canonical(t))
	if isInterface(t) {
		fmt.Fprint(&b, " ", canonical(t.Underlying()))
	}
	fmt.Fprintf(&b, " (%s) %s %s", canonical(m.Signature().Recv().Type()), m.Id(), canonical(m.Type()))
	return b.String()
}

// shapeEmitter writes a shape as no package's: every named type by its
// crate.
func shapeEmitter() *Emitter {
	return New(&facts.Facts{Types: &types.Info{}}, types.NewPackage("", ""))
}

func (e *Emitter) shapeDecl(t types.Type) string {
	if it, ok := t.(*types.Interface); ok {
		return shapeIfaceDecl(anonIface(it), it)
	}
	return e.anonStructDecl(t.(*types.Struct))
}

// ShapeName is the Rust name of an unnamed struct or interface type,
// which each crate that uses it imports in its root.
func ShapeName(t types.Type) string {
	if it, ok := t.(*types.Interface); ok {
		return anonIface(it)
	}
	return anonStruct(t.(*types.Struct))
}

func pointerTo(t types.Type) types.Type {
	t = types.Unalias(t)
	if _, ok := t.(*types.Pointer); ok || types.IsInterface(t) {
		return t
	}
	return types.NewPointer(t)
}

func filledFields(info *types.Info, lit *ast.CompositeLit) []*types.Var {
	t := core(info.TypeOf(lit))
	if p, ok := t.(*types.Pointer); ok {
		t = core(p.Elem())
	}
	st, ok := t.(*types.Struct)
	if !ok {
		return nil
	}
	var fields []*types.Var
	for i, x := range lit.Elts {
		if kv, ok := x.(*ast.KeyValueExpr); ok {
			for f := range st.Fields() {
				if f.Name() == kv.Key.(*ast.Ident).Name {
					fields = append(fields, f)
				}
			}
			continue
		}
		fields = append(fields, st.Field(i))
	}
	return fields
}

// UsedShapes are the unnamed struct and interface types a package's code
// uses that have Rust types of their own, by their names' order.
func UsedShapes(info *types.Info, pkg *types.Package) []types.Type {
	seen := map[string]types.Type{}
	visited := map[types.Type]bool{}
	var visit func(t types.Type)
	// The methods a struct promotes, whose wrappers name their types.
	visitPromoted := func(st *types.Struct) {
		for i := 0; i < st.NumFields(); i++ {
			if f := st.Field(i); f.Embedded() {
				ms := types.NewMethodSet(pointerTo(f.Type()))
				for k := 0; k < ms.Len(); k++ {
					visit(ms.At(k).Type())
				}
			}
		}
	}
	visit = func(t types.Type) {
		switch t := types.Unalias(t).(type) {
		case *types.Struct:
			if visited[t] {
				return
			}
			visited[t] = true
			// struct{} is ().
			if t.NumFields() > 0 {
				seen[anonStruct(t)] = t
			}
			for i := 0; i < t.NumFields(); i++ {
				visit(t.Field(i).Type())
			}
			visitPromoted(t)
		case *types.Interface:
			if ifaceShaped(t) {
				seen[anonIface(t)] = t
			}
			for i := 0; i < t.NumMethods(); i++ {
				visit(t.Method(i).Type())
			}
		case *types.Pointer:
			visit(t.Elem())
		case *types.Slice:
			visit(t.Elem())
		case *types.Array:
			visit(t.Elem())
		case *types.Map:
			visit(t.Key())
			visit(t.Elem())
		case *types.Chan:
			visit(t.Elem())
		case *types.Signature:
			for i := 0; i < t.Params().Len(); i++ {
				visit(t.Params().At(i).Type())
			}
			for i := 0; i < t.Results().Len(); i++ {
				visit(t.Results().At(i).Type())
			}
		case *types.Named:
			// A named type may contain itself through a pointer.
			if visited[t] {
				return
			}
			visited[t] = true
			for i := 0; i < t.TypeArgs().Len(); i++ {
				visit(t.TypeArgs().At(i))
			}
			switch t.Underlying().(type) {
			case *types.Struct, *types.Interface:
			default:
				visit(t.Underlying())
			}
			if t.Obj().Pkg() == pkg {
				switch u := t.Underlying().(type) {
				case *types.Struct:
					for i := 0; i < u.NumFields(); i++ {
						visit(u.Field(i).Type())
					}
					visitPromoted(u)
				case *types.Interface:
					for i := 0; i < u.NumMethods(); i++ {
						visit(u.Method(i).Type())
					}
				}
			}
		}
	}
	// Every expression's type, as a conversion's (*struct{ r int })(nil)
	// names a shape no declaration does, and the package's declarations. The
	// struct or interface literal a type declaration spells is the named
	// type's underlying type, not a shape of its own: the named type
	// visits its fields.
	declared := map[types.Type]bool{}
	for _, obj := range info.Defs {
		if tn, ok := obj.(*types.TypeName); ok && !tn.IsAlias() {
			if n, ok := tn.Type().(*types.Named); ok {
				declared[n.Underlying()] = true
			}
		}
	}
	for x, tv := range info.Types {
		// A builtin's operand is no value: the signature go/types
		// records for one call of it is the type of nothing.
		if tv.IsBuiltin() || tv.IsType() && declared[tv.Type] {
			continue
		}
		visit(tv.Type)
		if lit, ok := x.(*ast.CompositeLit); ok {
			for _, f := range filledFields(info, lit) {
				visit(f.Type())
			}
		}
	}
	for _, obj := range info.Defs {
		if obj != nil && obj.Pkg() == pkg {
			visit(obj.Type())
		}
	}
	var out []types.Type
	for _, k := range sortedKeys(seen) {
		out = append(out, seen[k])
	}
	return out
}
