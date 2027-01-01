package plain

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"strings"
	"unicode/utf8"
)

type textSources struct {
	unknown bool
	tokens  map[string]bool
	outputs []*textSources
}

func (s *textSources) include(other *textSources) {
	if other.unknown {
		s.unknown = true
	}
	for token := range other.tokens {
		s.add(token)
	}
}
func (s *textSources) add(token string) {
	if s.tokens == nil {
		s.tokens = map[string]bool{}
	}
	s.tokens[token] = true
}
func (s *textSources) known(check func(string) bool) bool {
	if s.unknown || len(s.tokens) == 0 {
		return false
	}
	for v := range s.tokens {
		if !check(v) {
			return false
		}
	}
	return true
}

func ascii(s string) bool {
	return strings.IndexFunc(s, func(r rune) bool { return r >= utf8.RuneSelf }) < 0
}

func (j *judge) source(obj types.Object) *textSources {
	if obj == nil {
		return &textSources{unknown: true}
	}
	if f := j.text[obj]; f != nil {
		return f
	}
	f := &textSources{}
	j.text[obj] = f
	return f
}

func (j *judge) stringsOf(x ast.Expr) *textSources {
	result := &textSources{}
	if x == nil {
		result.add("")
		return result
	}
	if k := j.TypesInfo.Types[x].Value; k != nil && k.Kind() == constant.String {
		result.add(constant.StringVal(k))
		return result
	}
	switch v := ast.Unparen(x).(type) {
	case *ast.Ident:
		return j.source(j.TypesInfo.ObjectOf(v))
	case *ast.CompositeLit:
		for _, el := range v.Elts {
			if _, ok := el.(*ast.KeyValueExpr); ok {
				result.unknown = true
				continue
			}
			j.flow(result, el, 0)
		}
		return result
	case *ast.CallExpr:
		if f := j.callee(v); f != nil && f.Pkg() == j.Types && f.Signature().Results().Len() == 1 {
			return j.source(f.Signature().Results().At(0))
		}
	}
	result.unknown = true
	return result
}

func (j *judge) flow(to *textSources, x ast.Expr, index int) *textSources {
	var from *textSources
	if x != nil {
		if call, ok := ast.Unparen(x).(*ast.CallExpr); ok {
			if f := j.callee(call); f != nil && f.Pkg() == j.Types && index < f.Signature().Results().Len() {
				from = j.source(f.Signature().Results().At(index))
			}
		}
	}
	if from == nil {
		from = j.stringsOf(x)
	}
	from.outputs = append(from.outputs, to)
	j.sources = append(j.sources, from)
	return from
}

func (j *judge) changedElsewhere(place ast.Expr) {
	for {
		item, ok := ast.Unparen(place).(*ast.IndexExpr)
		if !ok {
			break
		}
		place = item.X
	}
	if textValue(j.TypesInfo.TypeOf(place)) {
		j.stringsOf(place).unknown = true
	}
}

func textList(t types.Type) bool {
	_, list := t.Underlying().(*types.Slice)
	return list && textValue(t)
}

func textValue(t types.Type) bool {
	if t == nil {
		return false
	}
	if list, ok := t.Underlying().(*types.Slice); ok {
		t = list.Elem()
	}
	return is(t, types.IsString)
}

func (j *judge) feeds(obj types.Object, xs []ast.Expr, i int) {
	if obj == nil || !textValue(obj.Type()) {
		return
	}
	to := j.source(obj)
	var from *textSources
	switch {
	case len(xs) == 0:
		from = j.flow(to, nil, 0)
	case len(xs) == 1:
		from = j.flow(to, xs[0], i)
	case i < len(xs):
		from = j.flow(to, xs[i], 0)
	default:
		to.unknown = true
		return
	}
	if textList(obj.Type()) {
		to.outputs = append(to.outputs, from)
		j.sources = append(j.sources, to)
	}
}

func (j *judge) traceText() {
	j.text = map[types.Object]*textSources{}
	for _, file := range j.Syntax {
		for _, decl := range file.Decls {
			results := &types.Tuple{}
			if fn, ok := decl.(*ast.FuncDecl); ok {
				sig := j.TypesInfo.Defs[fn.Name].(*types.Func).Signature()
				results = sig.Results()
				if j.Name != "main" && fn.Name.IsExported() {
					for p := range sig.Params().Variables() {
						j.source(p).unknown = true
					}
				}
			}
			for n := range ast.Preorder(decl) {
				switch v := n.(type) {
				case *ast.UnaryExpr:
					if v.Op == token.AND {
						j.changedElsewhere(v.X)
					}
				case *ast.ValueSpec:
					for i, id := range v.Names {
						j.feeds(j.TypesInfo.ObjectOf(id), v.Values, i)
					}
				case *ast.AssignStmt:
					for i, x := range v.Lhs {
						switch dst := ast.Unparen(x).(type) {
						case *ast.Ident:
							obj := j.TypesInfo.ObjectOf(dst)
							if v.Tok != token.DEFINE && v.Tok != token.ASSIGN {
								j.source(obj).unknown = true
							} else {
								j.feeds(obj, v.Rhs, i)
							}
						case *ast.IndexExpr:
							j.stringsOf(dst.X).unknown = true
						}
					}
				case *ast.FuncLit:
					for p := range j.TypesInfo.TypeOf(v).(*types.Signature).Params().Variables() {
						j.source(p).unknown = true
					}
				case *ast.RangeStmt:
					if key := j.object(v.Key); key != nil && is(key.Type(), types.IsString) {
						j.source(key).unknown = true
					}
					if id, ok := v.Value.(*ast.Ident); ok && id.Name != "_" && is(j.TypesInfo.TypeOf(id), types.IsString) {
						j.flow(j.source(j.TypesInfo.ObjectOf(id)), v.X, 0)
					}
				case *ast.ReturnStmt:
					for i := range results.Len() {
						r := results.At(i)
						j.feeds(r, v.Results, i)
					}
				case *ast.CallExpr:
					if s, ok := ast.Unparen(v.Fun).(*ast.SelectorExpr); ok && j.TypesInfo.Selections[s] != nil {
						j.changedElsewhere(s.X)
					}
					if f := j.callee(v); f != nil && f.Pkg() == j.Types {
						for i := range f.Signature().Params().Len() {
							p := f.Signature().Params().At(i)
							if len(v.Args) > f.Signature().Params().Len() {
								j.source(p).unknown = true
							} else {
								j.feeds(p, v.Args, i)
							}
						}
					}
				}
			}
		}
	}
	for len(j.sources) > 0 {
		current := j.sources
		j.sources = nil
		for _, from := range current {
			for _, to := range from.outputs {
				before, unknown := len(to.tokens), to.unknown
				to.include(from)
				if len(to.tokens) != before || unknown != to.unknown {
					j.sources = append(j.sources, to)
				}
			}
		}
	}
}

func (j *judge) callee(c *ast.CallExpr) *types.Func {
	var id *ast.Ident
	switch v := calledName(c).(type) {
	case *ast.Ident:
		id = v
	case *ast.SelectorExpr:
		id = v.Sel
	default:
		return nil
	}
	fn, _ := declared(j.TypesInfo.Uses[id]).(*types.Func)
	return fn
}

func (j *judge) isArgList(x ast.Expr) bool {
	s, ok := ast.Unparen(x).(*ast.SelectorExpr)
	if !ok {
		return false
	}
	obj := j.TypesInfo.Uses[s.Sel]
	return obj != nil && obj.Name() == "Args" && obj.Pkg() != nil && obj.Pkg().Path() == "os" && obj.Parent() == obj.Pkg().Scope()
}
