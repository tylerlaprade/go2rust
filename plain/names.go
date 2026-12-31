package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"slices"
	"strings"
)

var rustKeywords = strings.Fields(`abstract as async await become box break const continue do dyn else enum extern false final fn for gen if
	impl in let loop macro match mod move mut override priv pub ref return static struct trait true try type typeof unsafe unsized use
	virtual where while yield`)

func identifier(name string) string {
	switch {
	case slices.Contains([]string{"self", "Self", "super", "crate"}, name):
		return name + "_"
	case slices.Contains(rustKeywords, name):
		return "r#" + name
	}
	return name
}

func isTypeName(obj types.Object) bool {
	_, ok := obj.(*types.TypeName)
	return ok
}

func rustName(obj types.Object) string {
	name := obj.Name()
	bare := strings.TrimLeft(name, "_")
	if bare == "" {
		return name
	}
	spell := snakeCase
	switch obj.(type) {
	case *types.TypeName:
		spell = camelCase
	case *types.Const:
		spell = upperCase
	}
	return identifier(name[:len(name)-len(bare)] + spell(bare))
}

func (e *writer) labelName(label string) string {
	name := strings.TrimPrefix(label, "'")
	letters := func(s string) string { return strings.ToLower(strings.ReplaceAll(s, "_", "")) }
	for n := range ast.Preorder(e.fn.Node) {
		mark, ok := n.(*ast.LabeledStmt)
		if !ok || strings.HasPrefix(name, mark.Label.Name) {
			continue
		}
		if a, b := letters(name), letters(mark.Label.Name); strings.HasPrefix(a, b) || strings.HasPrefix(b, a) {
			return label
		}
	}
	spelled := snakeCase(name)
	if spelled == "" || strings.ContainsAny(spelled[len(spelled)-1:], "0123456789") || strings.HasPrefix(name, "_") {
		return label
	}
	if slices.Contains(rustKeywords, spelled) {
		spelled += "_"
	}
	return "'" + spelled
}

func hides(scope *types.Scope, id *ast.Ident, obj types.Object) types.Object {
	name := rustName(obj)
	for s := scope.Innermost(id.Pos()); s != nil && s != types.Universe; s = s.Parent() {
		var nearest types.Object
		for _, n := range s.Names() {
			other := s.Lookup(n)
			if _, ok := other.(*types.PkgName); ok || n == "_" || isTypeName(other) != isTypeName(obj) || rustName(other) != name {
				continue
			}
			if at, _ := s.LookupParent(n, id.Pos()); at != s {
				continue
			}
			if nearest == nil || other.Pos() > nearest.Pos() {
				nearest = other
			}
		}
		if nearest != nil {
			if nearest == obj {
				return nil
			}
			return nearest
		}
	}
	return nil
}

func (j *judge) namesMeet() {
	scope := j.Types.Scope()
	var top []types.Object
	for _, name := range scope.Names() {
		obj := scope.Lookup(name)
		top = append(top, obj)
		if named, ok := types.Unalias(obj.Type()).(*types.Named); ok && isTypeName(obj) && named.Obj() == obj {
			var methods []types.Object
			for m := range named.Methods() {
				methods = append(methods, m)
			}
			j.oneName(methods)
		}
	}
	j.oneName(top)
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			switch n := n.(type) {
			case *ast.StructType:
				var fields []types.Object
				for field := range j.TypesInfo.TypeOf(n).(*types.Struct).Fields() {
					fields = append(fields, field)
				}
				j.oneName(fields)
			case *ast.Ident:
				obj := j.TypesInfo.Uses[n]
				if obj == nil || obj.Pkg() != j.Types || obj.Parent() == nil {
					continue
				}
				if _, ok := obj.(*types.PkgName); ok {
					continue
				}
				if other := hides(scope, n, obj); other != nil {
					j.sameName(n, obj, other)
				}
			}
		}
	}
}

func (j *judge) oneName(objs []types.Object) {
	type key struct {
		name  string
		types bool
	}
	first := map[key]types.Object{}
	for _, obj := range objs {
		if obj.Name() == "_" || obj.Name() == "init" {
			continue
		}
		k := key{rustName(obj), isTypeName(obj)}
		if other := first[k]; other != nil {
			j.sameName(obj, other, obj)
			continue
		}
		first[k] = obj
	}
}

func (j *judge) sameName(at interface{ Pos() token.Pos }, a, b types.Object) {
	j.no(at, "Rust would write "+a.Name()+" and "+b.Name()+" as one name, "+rustName(a))
}
