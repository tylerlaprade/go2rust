package facts

import (
	"go/ast"
	"go/types"
)

// NestedElts are a struct literal's elements as a literal in Rust nests
// them: those that name promoted fields in a literal of the embedded
// field that has them, in the place of the first. The literal it makes
// has no type of its own recorded.
func NestedElts(x *ast.CompositeLit, st *types.Struct, pkg *types.Package) []ast.Expr {
	var out []ast.Expr
	embedded := map[int]*ast.CompositeLit{}
	for _, el := range x.Elts {
		kv, ok := el.(*ast.KeyValueExpr)
		if !ok {
			return x.Elts
		}
		name := kv.Key.(*ast.Ident).Name
		_, index, _ := types.LookupFieldOrMethod(st, false, pkg, name)
		if index == nil {
			panic("facts: a struct literal names a field its type does not have: " + name)
		}
		if len(index) == 1 {
			out = append(out, el)
			continue
		}
		in := embedded[index[0]]
		if in == nil {
			in = &ast.CompositeLit{Lbrace: el.Pos()}
			embedded[index[0]] = in
			key := &ast.Ident{NamePos: el.Pos(), Name: st.Field(index[0]).Name()}
			out = append(out, &ast.KeyValueExpr{Key: key, Colon: el.Pos(), Value: in})
		}
		in.Elts, in.Rbrace = append(in.Elts, el), el.End()
	}
	return out
}
