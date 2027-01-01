package plain

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"

	"golang.org/x/tools/go/ast/astutil"
)

type builderUses struct {
	made    ast.Node
	name    *ast.Ident
	swaps   map[ast.Node]func(text *types.Var) ast.Node
	refused bool
}

func (j *judge) textBuilders() {
	builders := map[*types.Var]*builderUses{}
	of := func(v *types.Var) *builderUses {
		if builders[v] == nil {
			builders[v] = &builderUses{swaps: map[ast.Node]func(*types.Var) ast.Node{}}
		}
		return builders[v]
	}
	known := map[*ast.Ident]bool{}
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			switch n := n.(type) {
			case *ast.ValueSpec:
				if len(n.Names) != 1 || len(n.Values) > 1 || len(n.Values) == 1 && !emptyLiteral(n.Values[0]) {
					continue
				}
				if v := j.localBuilder(n.Names[0]); v != nil {
					of(v).made, of(v).name = n, n.Names[0]
				}
			case *ast.AssignStmt:
				if n.Tok != token.DEFINE || len(n.Lhs) != 1 || !emptyLiteral(n.Rhs[0]) {
					continue
				}
				if v := j.localBuilder(n.Lhs[0]); v != nil {
					of(v).made, of(v).name = n, n.Lhs[0].(*ast.Ident)
				}
			case *ast.ExprStmt:
				if id, swap := j.builderWrite(n); swap != nil {
					known[id] = true
					of(j.localBuilder(id)).swaps[n] = swap
				}
			case *ast.CallExpr:
				if id := j.builderMethod(n, "String"); id != nil {
					known[id] = true
					of(j.localBuilder(id)).swaps[n] = func(text *types.Var) ast.Node { return j.useAsText(id, text) }
				}
			case *ast.FuncLit:
				for inner := range ast.Preorder(n) {
					id, ok := inner.(*ast.Ident)
					if !ok {
						continue
					}
					if v := j.localBuilder(id); v != nil && (v.Pos() < n.Pos() || v.Pos() >= n.End()) {
						of(v).refused = true
					}
				}
			case *ast.Ident:
				if v := j.localBuilder(n); v != nil && j.TypesInfo.Uses[n] == v && !known[n] {
					of(v).refused = true
				}
			}
		}
	}
	swaps := map[ast.Node]func() ast.Node{}
	for v, uses := range builders {
		if uses.made == nil || uses.refused {
			continue
		}
		text := types.NewVar(v.Pos(), v.Pkg(), v.Name(), types.Typ[types.String])
		text.SetKind(types.LocalVar)
		types.NewScope(v.Parent(), token.NoPos, token.NoPos, "builder").Insert(text)
		j.underscores[text] = j.underscores[v]
		j.TypesInfo.Defs[uses.name] = text
		j.restores = append(j.restores, func() { j.TypesInfo.Defs[uses.name] = v })
		j.startEmpty(uses.made)
		for old, swap := range uses.swaps {
			swaps[old] = func() ast.Node { return swap(text) }
		}
	}
	j.exchange(swaps)
}

func emptyLiteral(x ast.Expr) bool {
	list, ok := ast.Unparen(x).(*ast.CompositeLit)
	return ok && len(list.Elts) == 0
}

func (j *judge) localBuilder(x ast.Expr) *types.Var {
	v, ok := j.object(x).(*types.Var)
	if !ok || v.Kind() != types.LocalVar {
		return nil
	}
	named, ok := types.Unalias(v.Type()).(*types.Named)
	if !ok || named.Obj().Pkg() == nil || named.Obj().Pkg().Path() != "strings" || named.Obj().Name() != "Builder" {
		return nil
	}
	return v
}

func (j *judge) builderMethod(c *ast.CallExpr, name string) *ast.Ident {
	sel, ok := c.Fun.(*ast.SelectorExpr)
	if !ok || sel.Sel.Name != name || j.localBuilder(sel.X) == nil {
		return nil
	}
	return ast.Unparen(sel.X).(*ast.Ident)
}

func (j *judge) builderWrite(s *ast.ExprStmt) (*ast.Ident, func(*types.Var) ast.Node) {
	c, ok := s.X.(*ast.CallExpr)
	if !ok {
		return nil, nil
	}
	write := func(id *ast.Ident, op token.Token, x func() ast.Expr) (*ast.Ident, func(*types.Var) ast.Node) {
		return id, func(text *types.Var) ast.Node {
			return &ast.AssignStmt{Lhs: []ast.Expr{j.useAsText(id, text)}, TokPos: c.Lparen, Tok: op, Rhs: []ast.Expr{x()}}
		}
	}
	if id := j.builderMethod(c, "WriteString"); id != nil {
		return write(id, token.ADD_ASSIGN, func() ast.Expr { return c.Args[0] })
	}
	if id := j.builderMethod(c, "Reset"); id != nil {
		return write(id, token.ASSIGN, func() ast.Expr { return j.fixedText(c.Lparen, "") })
	}
	for _, name := range []string{"WriteByte", "WriteRune"} {
		id := j.builderMethod(c, name)
		if id == nil {
			continue
		}
		letter := j.TypesInfo.Types[c.Args[0]].Value
		if letter == nil {
			return nil, nil
		}
		r, exact := constant.Int64Val(constant.ToInt(letter))
		if !exact || name == "WriteByte" && r > 127 {
			return nil, nil
		}
		return write(id, token.ADD_ASSIGN, func() ast.Expr { return j.fixedText(c.Args[0].Pos(), string(rune(r))) })
	}
	if j.functionName(c) != "fmt.Fprintf" {
		return nil, nil
	}
	to, ok := ast.Unparen(c.Args[0]).(*ast.UnaryExpr)
	if !ok || to.Op != token.AND || j.localBuilder(to.X) == nil {
		return nil, nil
	}
	return write(ast.Unparen(to.X).(*ast.Ident), token.ADD_ASSIGN, func() ast.Expr { return j.formatted(c) })
}

func (j *judge) useAsText(id *ast.Ident, text *types.Var) *ast.Ident {
	use := &ast.Ident{NamePos: id.NamePos, Name: id.Name}
	j.TypesInfo.Uses[use] = text
	tv := j.TypesInfo.Types[id]
	tv.Type = text.Type()
	j.TypesInfo.Types[use] = tv
	return use
}

func (j *judge) fixedText(at token.Pos, text string) ast.Expr {
	value := constant.MakeString(text)
	x := &ast.BasicLit{ValuePos: at, Kind: token.STRING, Value: value.ExactString()}
	tv, err := types.Eval(j.Fset, nil, token.NoPos, x.Value)
	if err != nil {
		panic(err)
	}
	tv.Type = types.Typ[types.String]
	j.TypesInfo.Types[x] = tv
	return x
}

func (j *judge) formatted(c *ast.CallExpr) ast.Expr {
	fun := c.Fun.(*ast.SelectorExpr)
	format := j.TypesInfo.Uses[fun.Sel].Pkg().Scope().Lookup("Sprintf")
	name := &ast.Ident{NamePos: fun.Sel.NamePos, Name: format.Name()}
	j.TypesInfo.Uses[name] = format
	sel := &ast.SelectorExpr{X: fun.X, Sel: name}
	tv := j.TypesInfo.Types[c.Fun]
	tv.Type = format.Type()
	j.TypesInfo.Types[sel], j.TypesInfo.Types[name] = tv, tv
	text := &ast.CallExpr{Fun: sel, Lparen: c.Lparen, Args: c.Args[1:], Ellipsis: c.Ellipsis, Rparen: c.Rparen}
	tv.Type = types.Typ[types.String]
	j.TypesInfo.Types[text] = tv
	return text
}

func (j *judge) startEmpty(made ast.Node) {
	switch made := made.(type) {
	case *ast.ValueSpec:
		typ, values := made.Type, made.Values
		made.Values = nil
		of := typ
		if of == nil {
			of = ast.Unparen(values[0]).(*ast.CompositeLit).Type
		}
		name := &ast.Ident{NamePos: of.Pos(), Name: "string"}
		j.TypesInfo.Uses[name] = types.Universe.Lookup("string")
		tv := j.TypesInfo.Types[of]
		tv.Type = types.Typ[types.String]
		j.TypesInfo.Types[name] = tv
		made.Type = name
		j.restores = append(j.restores, func() { made.Type, made.Values = typ, values })
	case *ast.AssignStmt:
		value := made.Rhs[0]
		made.Rhs[0] = j.fixedText(value.Pos(), "")
		j.restores = append(j.restores, func() { made.Rhs[0] = value })
	}
}

func (j *judge) exchange(swaps map[ast.Node]func() ast.Node) {
	if len(swaps) == 0 {
		return
	}
	back := map[ast.Node]ast.Node{}
	j.replaceNodes(func(old ast.Node) ast.Node {
		made := swaps[old]
		if made == nil {
			return nil
		}
		n := made()
		back[n] = old
		return n
	})
	j.restores = append(j.restores, func() {
		for j.replaceNodes(func(made ast.Node) ast.Node { return back[made] }) {
		}
	})
}

func (j *judge) replaceNodes(other func(ast.Node) ast.Node) bool {
	replaced := false
	for _, f := range j.Syntax {
		astutil.Apply(f, nil, func(c *astutil.Cursor) bool {
			if n := other(c.Node()); n != nil {
				c.Replace(n)
				replaced = true
			}
			return true
		})
	}
	return replaced
}
