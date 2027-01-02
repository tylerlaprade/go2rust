package plain

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"maps"
	"slices"
)

type counting struct {
	rowCounts map[types.Object]types.Object
	items     map[*ast.IndexExpr]string
	scans     map[ast.Stmt]scanLoop
	ranges    map[*ast.ForStmt]types.Object
	unsigned  map[types.Object]bool
}

func (e *writer) countLoops(body *ast.BlockStmt) {
	e.counting = counting{rowCounts: map[types.Object]types.Object{}, ranges: map[*ast.ForStmt]types.Object{}, unsigned: maps.Clone(e.dimensions), items: map[*ast.IndexExpr]string{}, scans: map[ast.Stmt]scanLoop{}}
	var uses []*ast.Ident
	for n := range ast.Preorder(body) {
		switch v := n.(type) {
		case *ast.AssignStmt:
			if v.Tok == token.DEFINE && len(v.Lhs) == 1 && e.builtin(v.Rhs[0]) == "len" {
				if obj := e.object(v.Lhs[0]); obj != nil {
					e.unsigned[obj] = true

				}
			}
		case *ast.RangeStmt:
			if obj := e.object(v.Key); obj != nil && types.Identical(obj.Type(), types.Typ[types.Int]) {
				switch e.typ(v.X).Underlying().(type) {
				case *types.Array, *types.Slice:
					e.unsigned[obj] = true
					if v.Value == nil && !e.changesVariable(v.Body, obj) {
						e.scan(v, v.Body, v.X, obj, nil)
					}
				}
			}
		case *ast.ForStmt:
			if counter := e.stableLoop(v); counter != nil {
				if e.indexed(v.Body, counter) && e.positiveBound(v.Cond.(*ast.BinaryExpr).Y) {
					if !e.dimensions[e.object(v.Cond.(*ast.BinaryExpr).Y)] && !e.scanCount(v, counter) {
						continue
					}
				}
				e.ranges[v] = counter
				e.countedJumps(v)
				if types.Identical(counter.Type(), types.Typ[types.Int]) && e.positiveBound(v.Init.(*ast.AssignStmt).Rhs[0]) {
					e.unsigned[counter] = true
				}
			}
		case *ast.Ident:
			if e.TypesInfo.Uses[v] != nil {
				uses = append(uses, v)
			}
		}
	}
	for {
		before := len(e.unsigned)
		for _, id := range uses {
			if obj := e.TypesInfo.Uses[id]; e.unsigned[obj] && !e.countUse(id) {
				delete(e.unsigned, obj)
			}
		}
		if len(e.unsigned) == before {
			return
		}
	}
}

func (j *judge) stableLoop(loop *ast.ForStmt) types.Object {
	init, ok := loop.Init.(*ast.AssignStmt)
	if !ok || init.Tok != token.DEFINE || len(init.Lhs) != 1 {
		return nil
	}
	obj := j.object(init.Lhs[0])
	if obj == nil || !is(obj.Type(), types.IsInteger) || j.changesVariable(loop.Body, obj) {
		return nil
	}
	post, ok := loop.Post.(*ast.IncDecStmt)
	if !ok || post.Tok != token.INC || j.object(post.X) != obj {
		return nil
	}
	check, ok := loop.Cond.(*ast.BinaryExpr)
	if !ok || j.object(check.X) != obj || check.Op != token.LSS && check.Op != token.LEQ {
		return nil
	}
	if check.Op == token.LEQ {
		k := j.TypesInfo.Types[check.Y].Value
		if k == nil {
			return nil
		}
		bits := j.TypesSizes.Sizeof(obj.Type()) * 8
		if !is(obj.Type(), types.IsUnsigned) {
			bits--
		}
		limit := constant.BinaryOp(constant.Shift(constant.MakeInt64(1), token.SHL, uint(bits)), token.SUB, constant.MakeInt64(1))
		if constant.Compare(constant.ToInt(k), token.GEQ, limit) {
			return nil
		}
	}
	bound := check.Y
	if j.TypesInfo.Types[bound].Value == nil {
		if j.builtin(bound) == "len" {
			bound = bound.(*ast.CallExpr).Args[0]
			if j.isMap(bound) {
				return nil
			}
		}
		if _, field := ast.Unparen(bound).(*ast.SelectorExpr); field {
			if !j.keepsBound(loop.Body, bound) {
				return nil
			}
			return obj
		}
		value := j.object(bound)
		if value == nil || j.changesVariable(loop, value) {
			return nil
		}
	}
	return obj
}

func (j *judge) keepsBound(body *ast.BlockStmt, bound ast.Expr) bool {
	at := j.placeOf(bound)
	if at == nil || at.field == nil || j.changesVariable(body, at.root) || !j.keepsField(at, []ast.Node{body}) {
		return false
	}
	for n := range ast.Preorder(body) {
		if slices.ContainsFunc(j.writes(n), func(place ast.Expr) bool {
			sel, ok := ast.Unparen(place).(*ast.SelectorExpr)
			return ok && j.TypesInfo.Uses[sel.Sel] == types.Object(at.field)
		}) {
			return false
		}
	}
	return true
}

func (e *writer) positiveBound(x ast.Expr) bool {
	k := e.TypesInfo.Types[x].Value
	return e.unsigned[e.object(x)] || e.builtin(x) == "len" || k != nil && constant.Sign(k) >= 0
}

func (e *writer) countUse(id *ast.Ident) bool {
	switch p := e.parents[id].(type) {
	case *ast.IncDecStmt:
		loop, ok := e.parents[p].(*ast.ForStmt)
		return ok && loop.Post == p && e.ranges[loop] != nil
	case *ast.IndexExpr:
		return p.Index == id && !e.isMap(p.X)
	case *ast.SliceExpr:
		return p.X != id
	case *ast.CallExpr:
		return e.builtin(p) == "make"
	case *ast.BinaryExpr:
		if e.lineNumber(id, p) {
			return true
		}
		if !slices.Contains([]token.Token{token.EQL, token.NEQ, token.LEQ, token.LSS, token.GEQ, token.GTR}, p.Op) {
			return false
		}
		other, signs := p.X, []token.Token{token.GTR, token.GEQ, token.LEQ}
		if p.X == id {
			other, signs = p.Y, []token.Token{token.LSS, token.LEQ, token.GEQ}
		}
		if e.between(other, 0, 0) && slices.Contains(signs, p.Op) {
			return false
		}
		if e.positiveBound(other) {
			return true
		}
		if sub, ok := ast.Unparen(other).(*ast.BinaryExpr); ok && sub.Op == token.SUB && e.builtin(sub.X) == "len" && e.between(sub.Y, 1, 1) {
			for node := e.parents[p]; node != nil; node = e.parents[node] {
				loop, ok := node.(*ast.RangeStmt)
				if !ok || e.object(loop.Key) != e.object(id) || e.object(loop.X) == nil || loop.Value == nil || e.object(loop.X) != e.object(sub.X.(*ast.CallExpr).Args[0]) {
					continue
				}
				return !e.assigns(loop.Body, e.object(loop.X))
			}
		}
		return false
	}
	return false
}

func (e *writer) counted(loop *ast.ForStmt, obj types.Object) string {
	if scan, ok := e.scans[loop]; ok {
		return e.eachItem(loop, loop.Body, obj, scan)
	}
	start := loop.Init.(*ast.AssignStmt).Rhs[0]
	cond := loop.Cond.(*ast.BinaryExpr)
	expr := e.expr
	if e.unsigned[obj] {
		expr = e.indexValue
	}
	span := ".."
	if cond.Op == token.LEQ {
		span = "..="
	}
	over := e.mutableRow(loop, obj)
	if over == "" {
		first := expr(start)
		if e.TypesInfo.Types[cond.Y].Value == nil && e.TypesInfo.Types[start].Value != nil {
			first = e.indexValue(start)
		}
		over = first.span(expr(cond.Y), span).code
	}
	target := e.target(loop)
	body := e.body(loop.Body)
	if target.BodyLabel != "" {
		body = e.label(target.BodyLabel) + "{\n" + body + "}\n"
	}
	name := "_"
	if e.judge.mentions(loop.Body, obj) != 0 {
		name = e.name(obj)
	}
	return e.label(target.Label) + "for " + name + " in " + over + " {\n" + body + "}\n"
}

func (e *writer) lengthOf(x ast.Expr) string {
	if e.isArgList(x) {
		return e.library("env") + "::args_os().count()"
	}
	if c, ok := x.(*ast.CallExpr); ok && e.splits(c) {
		return e.pieces(c, e.expr(c.Args[0]).postfix()) + ".count()"
	}
	return e.measured(x) + ".len()"
}

type scanLoop struct {
	list, saved ast.Expr
	reads       []*ast.IndexExpr
	index       bool
}

func (e *writer) indexed(body *ast.BlockStmt, obj types.Object) bool {
	for n := range ast.Preorder(body) {
		if at, ok := n.(*ast.IndexExpr); ok && e.object(at.Index) == obj && !e.isMap(at.X) {
			return true
		}
	}
	return false
}

func (e *writer) scanCount(loop *ast.ForStmt, obj types.Object) bool {
	test := loop.Cond.(*ast.BinaryExpr)
	if test.Op != token.LSS || !e.between(loop.Init.(*ast.AssignStmt).Rhs[0], 0, 0) {
		return false
	}
	limit := test.Y
	var saved ast.Expr
	if e.builtin(limit) != "len" {
		block, ok := e.parents[loop].(*ast.BlockStmt)
		if !ok {
			return false
		}
		at := slices.Index(block.List, ast.Stmt(loop))
		if at < 1 {
			return false
		}
		set, ok := block.List[at-1].(*ast.AssignStmt)
		if !ok || len(set.Lhs) != 1 || e.object(set.Lhs[0]) != e.object(limit) || e.builtin(set.Rhs[0]) != "len" {
			return false
		}
		saved = limit
		limit = set.Rhs[0]
	}
	return e.scan(loop, loop.Body, limit.(*ast.CallExpr).Args[0], obj, saved)
}

func (e *writer) scan(loop ast.Stmt, body *ast.BlockStmt, list ast.Expr, index types.Object, saved ast.Expr) bool {
	owner := e.object(list)
	if owner == nil || e.view(list) || e.loans[owner] && saved != nil {
		return false
	}
	switch e.typ(list).Underlying().(type) {
	case *types.Array, *types.Slice:
	default:
		return false
	}
	scan := scanLoop{list: list, saved: saved}
	for n := range ast.Preorder(body) {
		if slices.ContainsFunc(e.writes(n), func(place ast.Expr) bool { return e.inPlace(place, owner) > 0 }) {
			return false
		}
		if v, ok := n.(*ast.Ident); ok {
			at, ok := e.parents[v].(*ast.IndexExpr)
			switch e.TypesInfo.Uses[v] {
			case owner:
				if !ok || at.X != v || e.object(at.Index) != index {
					return false
				}
				scan.reads = append(scan.reads, at)
			case index:
				if !ok || at.Index != v || e.object(at.X) != owner {
					scan.index = true
				}
			}
		}
	}
	if len(scan.reads) == 0 || scan.index && !e.unsigned[index] && !types.Identical(index.Type(), types.Typ[types.Int]) {
		return false
	}
	e.scans[loop] = scan
	return true
}

func (e *writer) eachItem(loop ast.Stmt, body *ast.BlockStmt, index types.Object, scan scanLoop) string {
	item := e.elementName(e.object(scan.list))
	for _, at := range scan.reads {
		e.items[at] = item
	}
	pattern := item
	if !e.clone(e.typ(scan.reads[0])) {
		pattern = "&" + item
	}
	list := e.listBase(scan.list, e.expr(scan.list)).postfix()
	if scan.saved != nil {
		list = atom(list).at(atom("").span(e.indexValue(scan.saved), "..").code).code
	}
	over := list
	switch {
	case packageVariable(e.object(scan.list)):
		over = list + ".iter()"
	case !e.loans[e.object(scan.list)]:
		over = "&" + list
	}
	if scan.index {
		pattern = tuple([]string{e.name(index), pattern})
		if e.unsigned[index] {
			over = list + ".iter().enumerate()"
		} else {
			over = "(0isize..).zip(" + over + ")"
		}
	}
	target := e.target(loop)
	content := e.body(body)
	if target.BodyLabel != "" {
		content = e.label(target.BodyLabel) + "{\n" + content + "}\n"
	}
	return e.label(target.Label) + "for " + pattern + " in " + over + " {\n" + content + "}\n"
}
