package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"slices"
)

func (j *judge) ownFunction(fn *types.Func) bool {
	return fn != nil && fn.Pkg() != nil && (fn.Pkg() == j.Types || j.local[fn.Pkg().Path()] != "")
}

func (j *judge) gatherArguments() {
	called := map[*ast.Ident]bool{}
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			switch n := n.(type) {
			case *ast.FuncDecl:
				j.gatherParameter(n.Type.Params)
			case *ast.CallExpr:
				if original, ok := n.Fun.(*ast.ParenExpr); ok {
					n.Fun = ast.Unparen(original)
					j.restores = append(j.restores, func() { n.Fun = original })
				}
				switch fun := n.Fun.(type) {
				case *ast.Ident:
					called[fun] = true
				case *ast.SelectorExpr:
					called[fun.Sel] = true
				}
				if fn := j.callee(n); j.ownFunction(fn) && fn.Signature().Variadic() && !n.Ellipsis.IsValid() {
					j.gatherCall(n, fn.Signature())
				}
			case *ast.Ident:
				if fn, ok := j.TypesInfo.Uses[n].(*types.Func); ok && j.ownFunction(fn) && fn.Signature().Variadic() && !called[n] {
					j.no(n, "a function that takes any number of arguments is kept as a value")
				}
			}
		}
	}
}

func (j *judge) gatherParameter(params *ast.FieldList) {
	if len(params.List) == 0 {
		return
	}
	last := params.List[len(params.List)-1]
	rest, ok := last.Type.(*ast.Ellipsis)
	if !ok {
		return
	}
	list := &ast.ArrayType{Lbrack: rest.Ellipsis, Elt: rest.Elt}
	tv := j.TypesInfo.Types[rest.Elt]
	tv.Type = types.NewSlice(tv.Type)
	j.TypesInfo.Types[list] = tv
	last.Type = list
	j.restores = append(j.restores, func() { last.Type = rest })
}

func (j *judge) gatherCall(c *ast.CallExpr, sig *types.Signature) {
	given := c.Args
	if len(given) == 1 {
		if _, several := j.TypesInfo.TypeOf(given[0]).(*types.Tuple); several {
			return
		}
	}
	at := sig.Params().Len() - 1
	if s, ok := ast.Unparen(c.Fun).(*ast.SelectorExpr); ok {
		if sel := j.TypesInfo.Selections[s]; sel != nil && sel.Kind() == types.MethodExpr {
			at++
		}
	}
	rest := &ast.CompositeLit{Lbrace: c.Rparen, Elts: given[at:], Rbrace: c.Rparen}
	if len(rest.Elts) > 0 {
		rest.Lbrace = rest.Elts[0].Pos()
	}
	j.TypesInfo.Types[rest] = types.TypeAndValue{Type: sig.Params().At(sig.Params().Len() - 1).Type()}
	c.Args, c.Ellipsis = append(slices.Clone(given[:at]), rest), c.Rparen
	j.restores = append(j.restores, func() { c.Args, c.Ellipsis = given, token.NoPos })
}
