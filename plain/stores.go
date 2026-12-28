package plain

import (
	"go/ast"
	"go/token"
	"go/types"
)

type mention int

const (
	unmentioned mention = iota
	read
	overwritten
)

type after func(v types.Object) mention

func (c *check) storedValues(d *ast.FuncDecl) {
	ends := func(types.Object) mention { return overwritten }
	for _, field := range d.Type.Params.List {
		for _, name := range field.Names {
			c.stored(name, func(v types.Object) mention { return c.firstOf(d.Body.List, v, ends) })
		}
	}
	c.storesIn(d.Body.List, ends)
}

func (c *check) stored(x ast.Expr, next after) {
	id, ok := ast.Unparen(x).(*ast.Ident)
	if !ok || id.Name == "_" {
		return
	}
	if v := c.info.ObjectOf(id); v != nil && next(v) != read {
		c.need(id, "a value that might never be read")
	}
}

func (c *check) storesIn(list []ast.Stmt, next after) {
	for i, s := range list {
		c.stores(s, func(v types.Object) mention { return c.firstOf(list[i+1:], v, next) })
	}
}

func (c *check) stores(s ast.Stmt, next after) {
	switch s := s.(type) {
	case *ast.AssignStmt:
		for _, x := range s.Lhs {
			c.stored(x, next)
		}
	case *ast.IncDecStmt:
		c.stored(s.X, next)
	case *ast.DeclStmt:
		if d, ok := s.Decl.(*ast.GenDecl); ok && d.Tok == token.VAR {
			for _, spec := range d.Specs {
				for _, name := range spec.(*ast.ValueSpec).Names {
					c.stored(name, next)
				}
			}
		}
	case *ast.BlockStmt:
		c.storesIn(s.List, next)
	case *ast.LabeledStmt:
		c.stores(s.Stmt, next)
	case *ast.IfStmt:
		if s.Init != nil {
			c.stores(s.Init, func(v types.Object) mention {
				return c.either(v, next, &ast.IfStmt{Cond: s.Cond, Body: s.Body, Else: s.Else})
			})
		}
		c.stores(s.Body, next)
		if s.Else != nil {
			c.stores(s.Else, next)
		}
	case *ast.ForStmt:
		again := func(v types.Object) mention {
			return c.either(v, next, &ast.ForStmt{Cond: s.Cond, Body: s.Body, Post: s.Post})
		}
		if s.Init != nil {
			c.stores(s.Init, again)
		}
		if s.Post != nil {
			c.stores(s.Post, again)
			c.stores(s.Body, func(v types.Object) mention { return c.either(v, again, s.Post) })
			return
		}
		c.stores(s.Body, again)
	}
}

func (c *check) firstOf(list []ast.Stmt, v types.Object, next after) mention {
	for _, s := range list {
		if m := c.first(s, v); m != unmentioned {
			return m
		}
		if leaves(s) {
			return overwritten
		}
	}
	return next(v)
}

func (c *check) either(v types.Object, next after, s ast.Stmt) mention {
	if m := c.first(s, v); m != unmentioned {
		return m
	}
	return next(v)
}

func (c *check) first(s ast.Stmt, v types.Object) mention {
	switch s := s.(type) {
	case nil:
		return unmentioned
	case *ast.AssignStmt:
		for _, x := range s.Rhs {
			if c.mentions(x, v) {
				return read
			}
		}
		for _, x := range s.Lhs {
			if c.mentions(x, v) {
				if s.Tok == token.ASSIGN {
					return overwritten
				}
				return read
			}
		}
		return unmentioned
	case *ast.BlockStmt:
		for _, inner := range s.List {
			if m := c.first(inner, v); m != unmentioned {
				return m
			}
		}
		return unmentioned
	case *ast.LabeledStmt:
		return c.first(s.Stmt, v)
	case *ast.IfStmt:
		return c.firstPart(v, s.Init, s.Cond, s.Body, s.Else)
	case *ast.ForStmt:
		return c.firstPart(v, s.Init, s.Cond, s.Body, s.Post)
	}
	if c.mentions(s, v) {
		return read
	}
	return unmentioned
}

func (c *check) firstPart(v types.Object, init ast.Stmt, cond ast.Expr, then *ast.BlockStmt, last ast.Stmt) mention {
	if m := c.first(init, v); m != unmentioned {
		return m
	}
	if cond != nil && c.mentions(cond, v) {
		return read
	}
	if m := c.first(then, v); m != unmentioned {
		return m
	}
	return c.first(last, v)
}

func (c *check) mentions(n ast.Node, v types.Object) bool {
	found := false
	ast.Inspect(n, func(n ast.Node) bool {
		if id, ok := n.(*ast.Ident); ok && c.info.ObjectOf(id) == v {
			found = true
		}
		return !found
	})
	return found
}
