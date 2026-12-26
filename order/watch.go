package order

import (
	"fmt"
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"slices"

	"golang.org/x/tools/go/ast/astutil"

	"go2rust/facts"
	"go2rust/rules"
)

var runtimeWatching = types.NewPackage(rules.RuntimeWatching, "watched")

var endOfVariable = types.NewNamed(types.NewTypeName(token.NoPos, runtimeWatching, "End", nil), types.NewStruct(nil, nil), nil)

type watching struct {
	*pass
	fset     *token.FileSet
	onlyLent func(v *types.Var) bool
	homes    map[*types.Var]*types.Var
	lending  map[*ast.Ident]bool
}

func WatchVariables(fset *token.FileSet, info *types.Info, pkg *types.Package, files []*ast.File, decided *facts.Facts) {
	addressed := facts.Compute(info, files, nil)
	onlyLent := func(v *types.Var) bool {
		return decided.ShapeOf(v) == facts.Plain && addressed.ShapeOf(v) == facts.Shared
	}
	for _, file := range files {
		for _, d := range file.Decls {
			w := &watching{pass: newPass(info, pkg, nil, d), fset: fset, onlyLent: onlyLent, homes: map[*types.Var]*types.Var{}, lending: map[*ast.Ident]bool{}}
			w.declaration(d)
		}
	}
}

func (w *watching) declaration(d ast.Decl) {
	type function struct {
		recv *ast.FieldList
		typ  *ast.FuncType
		body *ast.BlockStmt
	}
	var functions []function
	ast.Inspect(d, func(n ast.Node) bool {
		switch n := n.(type) {
		case *ast.FuncDecl:
			if n.Body != nil {
				functions = append(functions, function{n.Recv, n.Type, n.Body})
			}
		case *ast.FuncLit:
			functions = append(functions, function{nil, n.Type, n.Body})
		}
		return true
	})
	for _, f := range functions {
		f.body.List = w.list(f.body.List)
		homes := append(w.lendFields(f.recv), w.lendFields(f.typ.Params)...)
		if defers(f.body) || slices.ContainsFunc(w.fieldNames(f.typ.Results), func(name *ast.Ident) bool { return name.Name == "_" }) {
			w.lendNone(w.fieldNames(f.typ.Results))
		} else if results := w.lendFields(f.typ.Results); len(results) > 0 {
			homes = append(homes, results...)
			w.returnResults(f.typ.Results, f.body)
		}
		f.body.List = append(homes, f.body.List...)
	}
	astutil.Apply(d, func(c *astutil.Cursor) bool {
		id, ok := c.Node().(*ast.Ident)
		if !ok || w.lending[id] {
			return true
		}
		if v, ok := w.info.Uses[id].(*types.Var); ok && w.homes[v] != nil {
			star := &ast.StarExpr{Star: id.Pos(), X: w.use(w.homes[v])}
			w.info.Types[star] = variable(v.Type())
			c.Replace(star)
			return false
		}
		return true
	}, nil)
}

func (w *watching) fieldNames(fields *ast.FieldList) []*ast.Ident {
	var names []*ast.Ident
	if fields != nil {
		for _, f := range fields.List {
			names = append(names, f.Names...)
		}
	}
	return names
}

func (w *watching) lendFields(fields *ast.FieldList) []ast.Stmt {
	var out []ast.Stmt
	for _, name := range w.fieldNames(fields) {
		out = append(out, w.lend(name)...)
	}
	return out
}

func (w *watching) lendNone(names []*ast.Ident) {
	for _, name := range names {
		if v, ok := w.info.Defs[name].(*types.Var); ok && w.onlyLent(v) {
			panic("go2rust: this variable is on the stack and cannot be watched: " + w.described(v))
		}
	}
}

func (w *watching) returnResults(results *ast.FieldList, body *ast.BlockStmt) {
	ast.Inspect(body, func(n ast.Node) bool {
		switch n := n.(type) {
		case *ast.FuncLit:
			return false
		case *ast.ReturnStmt:
			if len(n.Results) > 0 {
				return false
			}
			for _, name := range w.fieldNames(results) {
				n.Results = append(n.Results, w.use(w.info.Defs[name].(*types.Var)))
			}
			return false
		}
		return true
	})
}

func (w *watching) described(v *types.Var) string {
	return w.fset.Position(v.Pos()).String() + " " + v.Name()
}

func (w *watching) lend(x ast.Expr) []ast.Stmt {
	id, ok := x.(*ast.Ident)
	if !ok {
		return nil
	}
	v, _ := w.info.Defs[id].(*types.Var)
	return w.lendVar(v)
}

func (w *watching) lendVar(v *types.Var) []ast.Stmt {
	if v == nil || !w.onlyLent(v) || w.homes[v] != nil {
		return nil
	}
	home := w.newVar(v.Pos(), v.Name()+"_home", types.NewPointer(v.Type()))
	end := w.newVar(v.Pos(), v.Name()+"_end", endOfVariable)
	w.homes[v] = home
	value := w.use(v)
	w.lending[value] = true
	return []ast.Stmt{
		w.define(home, w.watchingCall("home", home.Type(), v.Pos(), value)),
		w.define(end, w.watchingCall("end", endOfVariable, v.Pos(), w.use(home), w.text(v.Pos(), w.described(v)))),
	}
}

func (w *watching) text(pos token.Pos, s string) ast.Expr {
	lit := &ast.BasicLit{ValuePos: pos, Kind: token.STRING, Value: fmt.Sprintf("%q", s)}
	tv := value(types.Typ[types.String])
	tv.Value = constant.MakeString(s)
	w.info.Types[lit] = tv
	return lit
}

func (w *watching) watchingCall(name string, result types.Type, pos token.Pos, args ...ast.Expr) ast.Expr {
	var params []*types.Var
	for _, a := range args {
		params = append(params, types.NewParam(token.NoPos, runtimeWatching, "", w.info.TypeOf(a)))
	}
	results := types.NewTuple(types.NewParam(token.NoPos, runtimeWatching, "", result))
	f := types.NewFunc(token.NoPos, runtimeWatching, name, types.NewSignatureType(nil, nil, nil, types.NewTuple(params...), results, false))
	fun := &ast.Ident{NamePos: pos, Name: name}
	w.info.Uses[fun] = f
	w.info.Types[fun] = value(f.Type())
	call := &ast.CallExpr{Fun: fun, Lparen: pos, Args: args, Rparen: pos}
	w.info.Types[call] = value(result)
	return call
}

func (w *watching) list(stmts []ast.Stmt) []ast.Stmt {
	var out []ast.Stmt
	for _, s := range stmts {
		s, after := w.statement(s, nil)
		out = append(append(out, s), after...)
	}
	return out
}

func (w *watching) statement(s ast.Stmt, label *ast.LabeledStmt) (ast.Stmt, []ast.Stmt) {
	switch s := s.(type) {
	case *ast.LabeledStmt:
		inner, after := w.statement(s.Stmt, s)
		if inner != s.Stmt {
			return inner, after
		}
		return s, after
	case *ast.DeclStmt:
		return s, w.declared(s)
	case *ast.AssignStmt:
		return s, w.defined(s)
	case *ast.BlockStmt:
		s.List = w.list(s.List)
	case *ast.IfStmt:
		s.Body.List = w.list(s.Body.List)
		if s.Else != nil {
			s.Else, _ = w.statement(s.Else, nil)
		}
		return w.afterInit(&s.Init, s, label), nil
	case *ast.SwitchStmt:
		w.clauses(s.Body)
		return w.afterInit(&s.Init, s, label), nil
	case *ast.TypeSwitchStmt:
		w.clauses(s.Body)
		return w.afterInit(&s.Init, s, label), nil
	case *ast.SelectStmt:
		w.clauses(s.Body)
	case *ast.ForStmt:
		s.Body.List = w.list(s.Body.List)
	case *ast.RangeStmt:
		body := w.list(s.Body.List)
		if s.Tok == token.DEFINE {
			body = append(append(w.lend(s.Key), w.lend(s.Value)...), body...)
		}
		s.Body.List = body
	}
	return s, nil
}

func (w *watching) clauses(b *ast.BlockStmt) {
	for _, c := range b.List {
		switch c := c.(type) {
		case *ast.CaseClause:
			v, _ := w.info.Implicits[c].(*types.Var)
			c.Body = append(w.lendVar(v), w.list(c.Body)...)
		case *ast.CommClause:
			body := w.list(c.Body)
			if s, ok := c.Comm.(*ast.AssignStmt); ok {
				body = append(w.defined(s), body...)
			}
			c.Body = body
		}
	}
}

func (w *watching) declared(s *ast.DeclStmt) []ast.Stmt {
	var out []ast.Stmt
	if g := s.Decl.(*ast.GenDecl); g.Tok == token.VAR {
		for _, spec := range g.Specs {
			for _, name := range spec.(*ast.ValueSpec).Names {
				out = append(out, w.lend(name)...)
			}
		}
	}
	return out
}

func (w *watching) defined(s *ast.AssignStmt) []ast.Stmt {
	if s.Tok != token.DEFINE {
		return nil
	}
	var out []ast.Stmt
	for i, x := range s.Lhs {
		if v, ok := w.info.Uses[x.(*ast.Ident)].(*types.Var); ok && w.onlyLent(v) {
			again := w.newVar(x.Pos(), v.Name()+"_again", v.Type())
			s.Lhs[i] = w.def(again)
			out = append(out, w.store(x, w.use(again)))
			continue
		}
		out = append(out, w.lend(x)...)
	}
	return out
}

func (w *watching) afterInit(init *ast.Stmt, s ast.Stmt, label *ast.LabeledStmt) ast.Stmt {
	in, ok := (*init).(*ast.AssignStmt)
	if !ok || in.Tok != token.DEFINE {
		return s
	}
	if label != nil && w.gotos[label.Label.Name] {
		for _, x := range in.Lhs {
			w.lendNone([]*ast.Ident{x.(*ast.Ident)})
		}
		return s
	}
	lent := w.defined(in)
	if len(lent) == 0 {
		return s
	}
	if label != nil {
		s = label
	}
	return w.wrap(init, lent, s)
}
