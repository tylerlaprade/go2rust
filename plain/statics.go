package plain

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"regexp"
	"slices"
	"strings"
)

func packageVariable(o types.Object) bool {
	v, _ := o.(*types.Var)
	return v != nil && v.Pkg() != nil && v.Parent() == v.Pkg().Scope() && !isSentinel(v)
}

func (j *judge) variable(x ast.Expr) *types.Var {
	obj := j.object(x)
	if s, ok := ast.Unparen(x).(*ast.SelectorExpr); ok && j.TypesInfo.Selections[s] == nil {
		obj = j.TypesInfo.Uses[s.Sel]
	}
	v, _ := obj.(*types.Var)
	return v
}

func (j *judge) outsideFunctions(v *ast.ValueSpec) bool {
	_, file := j.parents[j.parents[v]].(*ast.File)
	return file
}

func (j *judge) static(v *ast.ValueSpec, name *ast.Ident) bool {
	t := j.TypesInfo.Defs[name].Type()
	if len(v.Values) == 0 {
		return fixedValue(t) && j.simple(t)
	}
	if len(v.Values) != len(v.Names) {
		return false
	}
	start := v.Values[slices.Index(v.Names, name)]
	fixed := j.startsFixed(start, t)
	if !fixed && (name.Name == "_" || !j.startsWorked(start)) {
		return false
	}
	return searchTypes(t, func(t types.Type, visit func(types.Type) bool) bool {
		if !fixed && (j.record(t) || failure(t)) {
			return false
		}
		switch v := t.Underlying().(type) {
		case *types.Slice:
			return visit(v.Elem())
		case *types.Map:
			return (fixed || j.simple(v.Key())) && visit(v.Elem())
		}
		return (fixed || j.simple(t)) && !j.hasCells(t) && !j.holdsCounted(t)
	})
}

func fixedValue(t types.Type) bool {
	return plainText(t) || is(t, types.IsNumeric|types.IsBoolean)
}

func (j *judge) startsFixed(x ast.Expr, t types.Type) bool {
	if fixedValue(t) {
		return j.simple(t) && j.TypesInfo.Types[x].Value != nil
	}
	list, ok := x.(*ast.CompositeLit)
	if !ok || j.record(t) {
		return false
	}
	var part types.Type
	switch t := t.Underlying().(type) {
	case *types.Struct:
		if len(list.Elts) != t.NumFields() {
			return false
		}
		return !slices.ContainsFunc(list.Elts, func(x ast.Expr) bool {
			if pair, ok := x.(*ast.KeyValueExpr); ok {
				x = pair.Value
			}
			return !j.startsFixed(x, j.TypesInfo.TypeOf(x))
		})
	case *types.Array:
		if int64(len(list.Elts)) < t.Len() && holdsRecords(t) {
			return false
		}
		part = t.Elem()
	case *types.Slice:
		part = t.Elem()
	case *types.Map:
		part = t.Elem()
	default:
		return false
	}
	for _, x := range list.Elts {
		if pair, ok := x.(*ast.KeyValueExpr); ok {
			if j.TypesInfo.Types[pair.Key].Value == nil {
				return false
			}
			x = pair.Value
		}
		if !j.startsFixed(x, part) {
			return false
		}
	}
	return true
}

func (j *judge) keepsStatic(id *ast.Ident) {
	v := j.TypesInfo.Uses[id]
	if !packageVariable(v) || v.Pkg() != j.Types && j.local[v.Pkg().Path()] == "" {
		return
	}
	x := ast.Expr(id)
	if s, ok := j.parents[x].(*ast.SelectorExpr); ok && s.Sel == id {
		x = s
	}
	whole := true
	for {
		switch p := j.parents[x].(type) {
		case *ast.ParenExpr:
			x = p
			continue
		case *ast.IndexExpr:
			if p.X == x {
				x, whole = p, false
				continue
			}
		case *ast.SelectorExpr:
			sel := j.TypesInfo.Selections[p]
			if sel.Kind() == types.FieldVal {
				x, whole = p, false
				continue
			}
			if _, pointer := sel.Obj().(*types.Func).Signature().Recv().Type().Underlying().(*types.Pointer); pointer {
				j.no(id, "a method may change a package variable")
			}
		}
		break
	}
	if j.reader.written(x) {
		j.no(id, "a package variable is changed")
	}
	if j.view(x) {
		j.no(id, "a package variable's list is shared")
	}
	switch p := j.parents[x].(type) {
	case *ast.UnaryExpr:
		if p.Op == token.AND {
			j.no(id, "the address of a package variable is taken")
		}
	case *ast.SliceExpr:
		if p.X == x && !plainText(j.TypesInfo.TypeOf(x)) {
			j.no(id, "a part of a package variable is shared")
		}
	case *ast.BinaryExpr:
		if whole && j.startsLate(v.Type()) {
			j.no(id, "a package variable is compared whole")
		}
	case *ast.CallExpr:
		if name := j.builtin(p); (name == "delete" || name == "append") && p.Args[0] == x {
			j.no(id, "a package variable is changed")
		}
	}
}

func holdsRecords(t types.Type) bool {
	switch t := t.Underlying().(type) {
	case *types.Array:
		return holdsRecords(t.Elem())
	case *types.Struct:
		return true
	}
	return false
}

func (e *writer) fixedZero(t types.Type) string {
	if array, ok := t.Underlying().(*types.Array); ok && !e.needsClone(t) {
		return fmt.Sprintf("[%s; %d]", e.fixedZero(array.Elem()), array.Len())
	}
	return e.zero(t)
}

func (j *judge) startsLate(t types.Type) bool {
	return !plainText(t) && j.needsClone(t)
}

func withoutParens(s string) string {
	if list, _ := parse(s); len(list) == 1 && list[0].text == "(" {
		return strings.TrimSuffix(strings.TrimPrefix(s, "("), ")")
	}
	return s
}

func (e *writer) startsStatic(x ast.Expr) bool {
	for n := e.parents[x]; n != nil; n = e.parents[n] {
		switch v := n.(type) {
		case *ast.CompositeLit, *ast.KeyValueExpr:
		case *ast.ValueSpec:
			return e.outsideFunctions(v)
		default:
			return false
		}
	}
	return false
}

var onlyNames = regexp.MustCompile(`^(\w|::|` + nameMark + `)+$`)

func (e *writer) staticItems(v *ast.ValueSpec) string {
	var out strings.Builder
	for i, name := range v.Names {
		obj := e.TypesInfo.Defs[name]
		if name.Name == "_" {
			continue
		}
		typ := e.rust(obj.Type())
		if plainText(obj.Type()) && !e.startUp.late[obj] {
			typ = "&str"
		}
		if e.pathValues[obj] != notPath {
			typ = e.pathType(e.pathValues[obj])
		}
		start := `""`
		switch {
		case e.startUp.worked[obj]:
			start = withoutParens(e.value(v.Values[i]))
		case len(v.Values) != 0:
			start = withoutParens(e.expr(v.Values[i]))
		case !plainText(obj.Type()):
			start = e.zero(obj.Type())
		}
		if e.startUp.late[obj] {
			e.late = true
			if made, call := strings.CutSuffix(start, "()"); call && onlyNames.MatchString(made) {
				start = made
			} else {
				start = "|| " + start
			}
			typ, start = "LazyLock<"+typ+">", "LazyLock::new("+start+")"
		}
		fmt.Fprintf(&out, "%sstatic %s: %s = %s;\n", e.visibility(obj), e.name(obj), typ, start)
	}
	return out.String()
}
