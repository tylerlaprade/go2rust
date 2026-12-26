package main

import (
	"go/ast"
	"go/token"
	"go/types"
	"slices"
	"strings"

	"golang.org/x/tools/go/packages"
)

const (
	gcMostInlined = 2000
	gcCostOfACall = 57
)

type loopsLeftOpen struct {
	in      *packages.Package
	by      map[types.Object]bool
	names   map[string]bool
	methods map[string][]*packages.Package
	hidden  map[types.Object]bool
}

func loopsGcLeavesOpen(roots []*packages.Package) *loopsLeftOpen {
	open := &loopsLeftOpen{by: map[types.Object]bool{}, names: map[string]bool{}, methods: map[string][]*packages.Package{}, hidden: map[types.Object]bool{}}
	packages.Visit(roots, nil, func(p *packages.Package) { open.addThoseOf(p) })
	return open
}

func (l *loopsLeftOpen) seenFrom(p *packages.Package) *loopsLeftOpen {
	seen := *l
	seen.in = p
	return &seen
}

func (l *loopsLeftOpen) addThoseOf(p *packages.Package) {
	seen := l.seenFrom(p)
	var functions []*ast.FuncDecl
	for _, file := range p.Syntax {
		for _, d := range file.Decls {
			f, ok := d.(*ast.FuncDecl)
			switch {
			case !ok:
			case f.Body == nil:
				l.hidden[p.TypesInfo.Defs[f.Name]] = true
			default:
				functions = append(functions, f)
			}
		}
	}
	for known := -1; known != len(l.by); {
		known = len(l.by)
		for _, f := range functions {
			if !seen.concernedIn(f.Body) {
				continue
			}
			seen.addVariables(p.TypesInfo, f.Body)
			if hasNoInlineDirective(f) || gcNeverInlines(p.TypesInfo, f.Body) {
				continue
			}
			if _, end := exitsOf(p.TypesInfo, f.Type, f.Body, seen); end == gcOutsideLoops {
				continue
			}
			object := p.TypesInfo.Defs[f.Name]
			if l.by[object] {
				continue
			}
			l.add(object)
			if f.Recv != nil {
				l.methods[f.Name.Name] = append(l.methods[f.Name.Name], p)
			}
		}
	}
}

func (l *loopsLeftOpen) add(object types.Object) {
	l.by[object] = true
	l.names[object.Name()] = true
}

func (l *loopsLeftOpen) concernedIn(body *ast.BlockStmt) bool {
	concerned := false
	ast.Inspect(body, func(n ast.Node) bool {
		switch n := n.(type) {
		case *ast.BranchStmt:
			concerned = concerned || n.Tok == token.GOTO
		case *ast.Ident:
			concerned = concerned || l.names[n.Name]
		}
		return !concerned
	})
	return concerned
}

func (l *loopsLeftOpen) addVariables(info *types.Info, body *ast.BlockStmt) {
	set := func(variable, value ast.Expr) {
		id, ok := ast.Unparen(variable).(*ast.Ident)
		if !ok || !l.mayBeLeftBy(info, value) {
			return
		}
		object, ok := info.ObjectOf(id).(*types.Var)
		if !ok {
			return
		}
		_, function := object.Type().Underlying().(*types.Signature)
		_, anyType := object.Type().(*types.TypeParam)
		if function || anyType {
			l.add(object)
		}
	}
	ast.Inspect(body, func(n ast.Node) bool {
		switch n := n.(type) {
		case *ast.AssignStmt:
			if len(n.Lhs) == len(n.Rhs) {
				for i := range n.Lhs {
					set(n.Lhs[i], n.Rhs[i])
				}
			}
		case *ast.ValueSpec:
			if len(n.Names) == len(n.Values) {
				for i := range n.Names {
					set(n.Names[i], n.Values[i])
				}
			}
		}
		return true
	})
}

func (l *loopsLeftOpen) mayBeLeftBy(info *types.Info, n ast.Node) bool {
	left := false
	ast.Inspect(n, func(n ast.Node) bool {
		switch n := n.(type) {
		case *ast.CallExpr:
			if name := calledName(n); name != nil && l.hidden[info.Uses[name]] {
				for _, x := range n.Args {
					if _, function := info.TypeOf(x).Underlying().(*types.Signature); !function {
						left = left || l.mayBeLeftBy(info, x)
					}
				}
				return false
			}
		case *ast.FuncLit:
			if !gcNeverInlines(info, n.Body) {
				_, end := exitsOf(info, n.Type, n.Body, l)
				left = left || end != gcOutsideLoops
			}
			return false
		case *ast.Ident:
			left = left || l.names[n.Name] && l.isLeftBy(info.Uses[n])
		}
		return !left
	})
	return left
}

func (l *loopsLeftOpen) isLeftBy(object types.Object) bool {
	switch object := object.(type) {
	case *types.Func:
		if recv := object.Signature().Recv(); recv != nil && types.IsInterface(recv.Type()) {
			return slices.ContainsFunc(l.methods[object.Name()], func(p *packages.Package) bool { return dependsOn(l.in, p) })
		}
		return l.by[object.Origin()]
	case *types.Var:
		return l.by[object.Origin()]
	}
	return false
}

func hasNoInlineDirective(f *ast.FuncDecl) bool {
	return f.Doc != nil && slices.ContainsFunc(f.Doc.List, func(c *ast.Comment) bool {
		return strings.HasPrefix(c.Text, "//go:noinline")
	})
}

func gcNeverInlines(info *types.Info, body *ast.BlockStmt) bool {
	never, cost := false, 0
	ast.Inspect(body, func(n ast.Node) bool {
		if x, ok := n.(ast.Expr); ok && info.Types[x].Value != nil {
			return false
		}
		switch n := n.(type) {
		case *ast.FuncLit:
			return false
		case *ast.DeferStmt, *ast.GoStmt, *ast.SelectStmt:
			never = true
		case *ast.IfStmt:
			c := gcExits{info: info}
			if always, never := c.static(n.Cond); always || never {
				return false
			}
			cost++
		case *ast.BinaryExpr:
			cost++
		case *ast.CallExpr:
			if f, ok := info.Uses[calledName(n)].(*types.Func); ok && f.Signature().Recv() != nil && types.IsInterface(f.Signature().Recv().Type()) {
				cost += gcCostOfACall
			}
		case *ast.Ident:
			switch object := info.Uses[n].(type) {
			case *types.Builtin:
				never = never || object.Name() == "recover"
			case *types.Var:
				if !object.IsField() {
					cost++
				}
			}
		}
		return !never && cost <= gcMostInlined
	})
	return never || cost > gcMostInlined
}

func calledName(call *ast.CallExpr) *ast.Ident {
	switch fun := ast.Unparen(call.Fun).(type) {
	case *ast.Ident:
		return fun
	case *ast.SelectorExpr:
		return fun.Sel
	}
	return nil
}
