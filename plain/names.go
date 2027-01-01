package plain

import (
	"go/ast"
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

func reserved(name string) bool { return identifier(name) != name }

func (j *judge) hiddenField(obj types.Object, name string) bool {
	f, ok := obj.(*types.Var)
	return ok && f.IsField() && j.cells[f.Origin()] && (slices.Contains(rustsOnValues, name) || slices.Contains(rustsOnShared, name))
}

func isTypeName(obj types.Object) bool {
	_, ok := obj.(*types.TypeName)
	return ok
}

func isConstant(obj types.Object) bool {
	_, ok := obj.(*types.Const)
	return ok
}

func (j *judge) rustName(obj types.Object) string {
	name := obj.Name()
	bare := strings.TrimLeft(name, "_")
	if bare == "" {
		return name
	}
	spell := snakeCase
	switch {
	case isTypeName(obj):
		spell = camelCase
	case isConstant(obj), packageVariable(obj):
		spell = upperCase
	}
	spelled := name[:len(name)-len(bare)] + spell(bare) + strings.Repeat("_", j.underscores[declared(obj)])
	if j.hiddenField(obj, spelled) {
		spelled += "_"
	}
	return identifier(spelled) + nameMark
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
	if reserved(spelled) {
		spelled += "_"
	}
	return "'" + spelled
}

func isWrittenInOneBlock(obj types.Object) bool {
	switch obj.(type) {
	case *types.Const, *types.TypeName:
		return true
	}
	return false
}

func (j *judge) hides(id *ast.Ident, obj types.Object) types.Object {
	name := j.rustName(obj)
	for s := j.Types.Scope().Innermost(id.Pos()); s != nil && s != types.Universe; s = s.Parent() {
		var nearest types.Object
		for _, n := range s.Names() {
			other := s.Lookup(n)
			if _, ok := other.(*types.PkgName); ok || n == "_" || isTypeName(other) != isTypeName(obj) || j.rustName(other) != name {
				continue
			}
			if at, _ := s.LookupParent(n, id.Pos()); at != s && !isWrittenInOneBlock(other) {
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

func (j *judge) separateNames() {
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
			j.separate(methods)
		}
	}
	j.separate(top)
	uses := map[*ast.Ident]types.Object{}
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			switch n := n.(type) {
			case *ast.FuncDecl:
				if recv := j.TypesInfo.Defs[n.Name].(*types.Func).Signature().Recv(); recv != nil {
					j.receivers[recv] = true
				}
			case *ast.StructType:
				var fields []types.Object
				for field := range j.TypesInfo.TypeOf(n).(*types.Struct).Fields() {
					fields = append(fields, field)
				}
				j.separate(fields)
			case *ast.Ident:
				obj := j.TypesInfo.Uses[n]
				if obj == nil || obj.Pkg() != j.Types || obj.Parent() == nil || j.receivers[obj] {
					continue
				}
				if _, ok := obj.(*types.PkgName); !ok {
					uses[n] = obj
				}
			}
		}
	}
	for {
		hiding := map[types.Object]bool{}
		for id, obj := range uses {
			if other := j.hides(id, obj); other != nil {
				hiding[other] = true
			}
		}
		if len(hiding) == 0 {
			return
		}
		for obj := range hiding {
			j.underscores[obj]++
		}
	}
}

func (j *judge) separate(objs []types.Object) {
	type key struct {
		name  string
		types bool
	}
	isMain := func(obj types.Object) bool { return obj.Name() == "main" && obj.Parent() == j.Types.Scope() }
	slices.SortFunc(objs, func(a, b types.Object) int {
		switch {
		case isMain(a):
			return -1
		case isMain(b):
			return 1
		}
		return strings.Compare(a.Name(), b.Name())
	})
	taken := map[key]bool{}
	for _, obj := range objs {
		if obj.Name() == "_" || obj.Name() == "init" {
			continue
		}
		for taken[key{j.rustName(obj), isTypeName(obj)}] {
			j.underscores[obj]++
		}
		taken[key{j.rustName(obj), isTypeName(obj)}] = true
	}
}
