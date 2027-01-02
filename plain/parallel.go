package plain

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"

	"go2rust/facts"
)

type parallelLoop struct {
	worker        *ast.GoStmt
	index, output *types.Var
	elements      []*ast.IndexExpr
}

func (j *judge) parallelGroup(block *ast.BlockStmt, at int, group types.Object) bool {
	list := block.List
	if at == 0 || at+3 >= len(list) {
		return false
	}
	loop, ok := list[at+2].(*ast.RangeStmt)
	if !ok || loop.Tok != token.DEFINE || loop.Value != nil || len(loop.Body.List) != 1 {
		return false
	}
	add, _ := j.groupCall(list[at+1], group)
	wait, _ := j.groupCall(list[at+3], group)
	start, ok := loop.Body.List[0].(*ast.GoStmt)
	if add != "Add" || wait != "Wait" || !ok || j.mentions(block, group) != 3 {
		return false
	}
	lit, ok := start.Call.Fun.(*ast.FuncLit)
	if !ok || lit.Type.Results != nil || !j.doneFirst(lit.Body, group) {
		return false
	}
	key := j.variable(loop.Key)
	if key == nil || !types.Identical(key.Type(), types.Typ[types.Int]) {
		return false
	}
	index := key
	switch len(start.Call.Args) {
	case 0:
		if !facts.EachPassHasItsOwnVariables(j.TypesInfo, loop) {
			j.no(loop.Key, "the goroutines share one loop variable before Go 1.22")
			return false
		}
	case 1:
		params := j.TypesInfo.TypeOf(lit).(*types.Signature)
		if params.Variadic() || j.object(start.Call.Args[0]) != key || j.mentions(lit.Body, key) != 0 {
			return false
		}
		index = params.Params().At(0)
		if !types.Identical(index.Type(), key.Type()) {
			return false
		}
	default:
		return false
	}
	made, ok := list[at-1].(*ast.AssignStmt)
	if !ok || made.Tok != token.DEFINE || len(made.Lhs) != 1 || j.builtin(made.Rhs[0]) != "make" {
		return false
	}
	makeList := made.Rhs[0].(*ast.CallExpr)
	output := j.variable(made.Lhs[0])
	if output == nil || !parallelList(output.Type()) || len(makeList.Args) != 2 || j.view(made.Lhs[0]) {
		return false
	}
	count := list[at+1].(*ast.ExprStmt).X.(*ast.CallExpr).Args[0]
	if !j.parallelCount(block, at, loop.X, count) || !j.parallelCount(block, at, loop.X, makeList.Args[1]) {
		j.no(loop, "the loop, the WaitGroup and the output list need the same length")
		return false
	}
	plan := parallelLoop{worker: start, index: index, output: output}
	if !j.computesElement(&plan, lit.Body) {
		return false
	}
	j.parallel[loop] = plan
	j.goroutines[start] = goroutine{call: start.Call, body: lit.Body}
	j.vanishes[lit.Body.List[0]] = true
	for _, s := range []ast.Stmt{list[at], list[at+1], list[at+3]} {
		j.vanishes[s] = true
	}
	return true
}

func parallelList(t types.Type) bool {
	list := borrowedList(t)
	if list == nil {
		return false
	}
	elem := list.Elem()
	if inner := borrowedList(elem); inner != nil {
		elem = inner.Elem()
	}
	return is(elem, types.IsNumeric|types.IsBoolean)
}

func (j *judge) parallelCount(block *ast.BlockStmt, at int, over, count ast.Expr) bool {
	if is(j.TypesInfo.TypeOf(over), types.IsInteger) {
		return (j.variable(over) != nil || j.TypesInfo.Types[over].Value != nil) && j.sameIndex(over, count)
	}
	input := j.variable(over)
	if input == nil || borrowedList(input.Type()) == nil || j.changesVariable(block, input) {
		return false
	}
	if name := j.variable(count); name != nil {
		if j.changesVariable(block, name) {
			return false
		}
		for _, s := range block.List[:at-1] {
			if set, ok := s.(*ast.AssignStmt); ok && set.Tok == token.DEFINE && len(set.Lhs) == 1 && j.object(set.Lhs[0]) == name {
				count = set.Rhs[0]
				break
			}
		}
	}
	return j.builtin(count) == "len" && j.object(count.(*ast.CallExpr).Args[0]) == input
}

func (j *judge) computesElement(plan *parallelLoop, body *ast.BlockStmt) bool {
	writes := false
	for _, part := range j.reached(body) {
		for node := range ast.Preorder(part) {
			switch n := node.(type) {
			case *ast.ForStmt:
				if j.stableLoop(n) == nil {
					j.no(n, "a worker has a loop whose end is not known")
					return false
				}
			case *ast.GoStmt, *ast.FuncLit, *ast.SendStmt, *ast.SelectStmt:
				j.no(node, "a worker in a loop starts or waits for other work")
				return false
			case *ast.DeferStmt:
				if part != body || n != body.List[0] {
					j.no(n, "a worker in a loop defers more than Done")
					return false
				}
			case *ast.ReturnStmt:
				if part == body {
					j.no(n, "a worker can leave its share of the loop early")
					return false
				}
			case *ast.UnaryExpr:
				if n.Op == token.ARROW || n.Op == token.AND {
					j.no(n, "a worker receives from a channel or takes an address")
					return false
				}
			case *ast.CallExpr:
				if n == body.List[0].(*ast.DeferStmt).Call || j.TypesInfo.Types[n.Fun].IsType() || j.functionDecls[j.callee(n)] != nil {
					continue
				}
				switch j.builtin(n) {
				case "len", "make":
				default:
					j.no(n, "a worker in a loop calls something other than a calculation")
					return false
				}
			case *ast.Ident:
				v, _ := j.TypesInfo.Uses[n].(*types.Var)
				if v == nil || v.IsField() || v == plan.index || part.Pos() <= v.Pos() && v.Pos() < part.End() {
					continue
				}
				if v == plan.output {
					item, ok := j.parents[n].(*ast.IndexExpr)
					if !ok || item.X != n || j.object(item.Index) != plan.index {
						j.no(n, "a worker uses another element of its output list")
						return false
					}
					plan.elements = append(plan.elements, item)
				} else if packageVariable(v) || !isWaitGroup(v.Type()) && !is(v.Type(), types.IsNumeric|types.IsBoolean) && !(isParameter(v) && j.loans[v] && parallelList(v.Type())) {
					j.no(n, "a worker shares more than numbers, booleans or a borrowed list")
					return false
				}
			}
			for _, place := range j.writes(node) {
				root, _ := j.rootOf(place)
				if root == plan.output {
					writes = true
				} else if root != nil && (root == plan.index || root.Pos() < part.Pos() || root.Pos() >= part.End()) {
					j.no(place, "a worker changes something outside its own element")
					return false
				}
			}
		}
	}
	return writes
}

func (e *writer) parallelRows(plan parallelLoop) string {
	thread := e.library("thread")
	scope := e.scopeName()
	output, index := e.name(plan.output), e.name(plan.index)
	chunk := e.temp("chunk", "rows", "portion")
	item := e.elementName(plan.output)
	for _, x := range plan.elements {
		defer e.keep(x, atom(item).prefix("*"))()
	}
	run := e.goroutines[plan.worker]
	size := output + ".len().div_ceil(" + thread + "::available_parallelism().map_or(1, usize::from)).max(1)"
	share := e.temp("share", "chunk_size", "width")
	before := "let " + share + " = " + size + ";\n"
	chunks := chunk + " in " + output + ".chunks_mut(" + share + ")"
	loop := item + " in " + chunk
	if e.judge.mentions(run.body, plan.index) > len(plan.elements) {
		part := e.temp("part", "section", "batch")
		chunks = "(" + part + ", " + chunk + ") in " + output + ".chunks_mut(" + share + ").enumerate()"
		start := atom(part).combine(token.MUL, atom(share))
		if !e.unsigned[plan.index] {
			start = start.cast("isize")
		}
		loop = "(" + index + ", " + item + ") in " + start.span(atom(""), "..").method("zip", chunk).code
	}
	return before + fmt.Sprintf(`%s::scope(|%s| {
for %s {
%s.spawn(move || {
for %s {
%s}
});
}
});
`, thread, scope, chunks, scope, loop, e.body(run.body))
}

func checkParallelExits(judges []*judge) {
	for _, j := range judges {
		if len(j.parallel) == 0 {
			continue
		}
		for _, other := range judges {
			for _, file := range other.Syntax {
				for node := range ast.Preorder(file) {
					switch n := node.(type) {
					case *ast.DeferStmt:
						if other.functionName(n.Call) != "sync.WaitGroup.Done" {
							other.no(n, "a deferred call can run after a worker in a loop crashes")
						}
					case *ast.GoStmt:
						if loop, ok := other.parents[other.parents[n]].(*ast.RangeStmt); !ok || other.parallel[loop].worker != n {
							other.no(n, "another goroutine can observe a worker in a loop crashing")
						}
					}
				}
			}
		}
		return
	}
}
