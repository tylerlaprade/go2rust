package facts

import (
	"go/ast"
	"go/token"
	"go/types"
)

type KeptPointers func(fn *types.Func) []bool

type declaredFunc struct {
	fn     *types.Func
	params []*types.Var
	body   *ast.BlockStmt
}

func PointersFunctionsKeep(info *types.Info, files []*ast.File, imported KeptPointers) map[*types.Func][]bool {
	declared := functionsWithBodies(info, files)
	table := map[*types.Func][]bool{}
	for _, d := range declared {
		table[d.fn] = make([]bool, len(d.params))
	}
	kept := func(fn *types.Func) []bool {
		if k, ok := table[fn.Origin()]; ok {
			return k
		}
		return imported(fn.Origin())
	}
	fl := &pointerFlow{info: info, parents: parentsOf(files), kept: kept, defersRunInTime: true}
	for changed := true; changed; {
		changed = false
		for _, d := range declared {
			for i, p := range d.params {
				if !table[d.fn][i] && (!isPointer(p.Type()) || fl.keepsParam(p, d.body)) {
					table[d.fn][i] = true
					changed = true
				}
			}
		}
	}
	return table
}

func functionsWithBodies(info *types.Info, files []*ast.File) []declaredFunc {
	var out []declaredFunc
	for _, file := range files {
		for _, d := range file.Decls {
			fd, ok := d.(*ast.FuncDecl)
			if !ok || fd.Body == nil {
				continue
			}
			fn, ok := info.Defs[fd.Name].(*types.Func)
			if !ok {
				continue
			}
			sig := fn.Type().(*types.Signature)
			var params []*types.Var
			if r := sig.Recv(); r != nil {
				params = append(params, r)
			}
			for i := 0; i < sig.Params().Len(); i++ {
				params = append(params, sig.Params().At(i))
			}
			out = append(out, declaredFunc{fn, params, fd.Body})
		}
	}
	return out
}

func isPointer(t types.Type) bool {
	_, ok := t.Underlying().(*types.Pointer)
	return ok
}

func parentsOf(files []*ast.File) map[ast.Node]ast.Node {
	parents := map[ast.Node]ast.Node{}
	for _, file := range files {
		var around []ast.Node
		ast.Inspect(file, func(n ast.Node) bool {
			if n == nil {
				around = around[:len(around)-1]
				return true
			}
			if len(around) > 0 {
				parent := around[len(around)-1]
				if other, ok := parents[n]; ok && other != parent {
					parent = usedInSeveralPlaces
				}
				parents[n] = parent
			}
			around = append(around, n)
			return true
		})
	}
	return parents
}

var usedInSeveralPlaces = &ast.BadExpr{}

type pointerFlow struct {
	info            *types.Info
	parents         map[ast.Node]ast.Node
	kept            KeptPointers
	defersRunInTime bool
}

func (fl *pointerFlow) keepsParam(p *types.Var, body *ast.BlockStmt) bool {
	keeps := false
	ast.Inspect(body, func(n ast.Node) bool {
		if keeps {
			return false
		}
		switch n := n.(type) {
		case *ast.FuncLit:
			if call, ok := fl.parent(n).(*ast.CallExpr); ok && call.Fun == fl.parenthesized(n) && fl.callsInTime(call) {
				return true
			}
			keeps = uses(fl.info, n.Body, p)
			return false
		case *ast.Ident:
			keeps = fl.info.Uses[n] == p && !fl.pointerStays(n)
		}
		return true
	})
	return keeps
}

func uses(info *types.Info, in ast.Node, v *types.Var) bool {
	found := false
	ast.Inspect(in, func(n ast.Node) bool {
		if id, ok := n.(*ast.Ident); ok && info.Uses[id] == v {
			found = true
		}
		return !found
	})
	return found
}

func (fl *pointerFlow) parent(n ast.Expr) ast.Node {
	return fl.parents[fl.parenthesized(n)]
}

func (fl *pointerFlow) parenthesized(n ast.Expr) ast.Expr {
	for {
		p, ok := fl.parents[n].(*ast.ParenExpr)
		if !ok {
			return n
		}
		n = p
	}
}

func (fl *pointerFlow) pointerStays(x ast.Expr) bool {
	x = fl.parenthesized(x)
	switch p := fl.parents[x].(type) {
	case *ast.SelectorExpr:
		sel := fl.info.Selections[p]
		if sel == nil {
			return false
		}
		switch sel.Kind() {
		case types.FieldVal:
			return fl.placeStays(p)
		case types.MethodVal:
			return fl.receiverStays(p, sel)
		}
		return false
	case *ast.StarExpr:
		return fl.placeStays(p)
	case *ast.IndexExpr:
		return p.X == x && pointsToArray(fl.info.TypeOf(x)) && fl.placeStays(p)
	case *ast.CallExpr:
		return fl.operandStays(p, x)
	case *ast.BinaryExpr:
		return p.Op == token.EQL || p.Op == token.NEQ
	case *ast.RangeStmt:
		return p.X == x && pointsToArray(fl.info.TypeOf(x))
	}
	return false
}

func pointsToArray(t types.Type) bool {
	p, ok := t.Underlying().(*types.Pointer)
	if !ok {
		return false
	}
	_, ok = p.Elem().Underlying().(*types.Array)
	return ok
}

func (fl *pointerFlow) placeStays(place ast.Expr) bool {
	place = fl.parenthesized(place)
	t := fl.info.TypeOf(place)
	switch p := fl.parents[place].(type) {
	case *ast.BadExpr:
		return false
	case *ast.UnaryExpr:
		return p.Op != token.AND || fl.pointerStays(p)
	case *ast.SelectorExpr:
		sel := fl.info.Selections[p]
		if sel == nil {
			return false
		}
		if isPointer(t) {
			return true
		}
		switch sel.Kind() {
		case types.FieldVal:
			return fl.placeStays(p)
		case types.MethodVal:
			return fl.receiverStays(p, sel)
		}
		return false
	case *ast.IndexExpr:
		return p.X != place || !MayBeArray(t) || fl.placeStays(p)
	case *ast.SliceExpr:
		return p.X != place || !MayBeArray(t)
	}
	return true
}

func (fl *pointerFlow) receiverStays(s *ast.SelectorExpr, sel *types.Selection) bool {
	method, ok := sel.Obj().(*types.Func)
	if !ok {
		return false
	}
	if !isPointer(method.Type().(*types.Signature).Recv().Type()) {
		return true
	}
	call, ok := fl.parent(s).(*ast.CallExpr)
	return ok && call.Fun == fl.parenthesized(s) && fl.callsInTime(call) && fl.isLetGo(method, 0)
}

func (fl *pointerFlow) isLetGo(fn *types.Func, param int) bool {
	kept := fl.kept(fn)
	return param < len(kept) && !kept[param]
}

func (fl *pointerFlow) callsInTime(call *ast.CallExpr) bool {
	switch fl.parent(call).(type) {
	case *ast.DeferStmt:
		return fl.defersRunInTime
	case *ast.GoStmt, *ast.BadExpr:
		return false
	}
	return true
}

func (fl *pointerFlow) operandStays(call *ast.CallExpr, operand ast.Expr) bool {
	if fun, ok := fl.info.Types[call.Fun]; ok && fun.IsType() {
		return isPointer(fun.Type) && fl.pointerStays(call) || fl.isHiddenFromEscapeAnalysis(call, fun.Type)
	}
	if !fl.callsInTime(call) {
		return false
	}
	for i, a := range call.Args {
		if a == operand {
			return fl.argumentStays(call, i)
		}
	}
	return false
}

func (fl *pointerFlow) isHiddenFromEscapeAnalysis(conversion *ast.CallExpr, to types.Type) bool {
	if to != types.Typ[types.UnsafePointer] {
		return false
	}
	call, ok := fl.parent(conversion).(*ast.CallExpr)
	if !ok || !fl.callsInTime(call) {
		return false
	}
	fn, _ := fl.called(call)
	return fn != nil && fn.FullName() == "internal/abi.NoEscape"
}

func (fl *pointerFlow) argumentStays(call *ast.CallExpr, i int) bool {
	if fun := ast.Unparen(call.Fun); fl.info.Types[fun].IsBuiltin() {
		id, ok := fun.(*ast.Ident)
		return ok && (id.Name == "len" || id.Name == "cap")
	}
	fn, params := fl.called(call)
	if fn == nil {
		return false
	}
	sig := fn.Type().(*types.Signature)
	if r := sig.Recv(); r != nil && types.IsInterface(r.Type()) {
		return false
	}
	if sig.Variadic() && i >= sig.Params().Len()-1 || !isPointer(sig.Params().At(i).Type()) {
		return false
	}
	return fl.isLetGo(fn, params+i)
}

func (fl *pointerFlow) called(call *ast.CallExpr) (fn *types.Func, firstParam int) {
	fun := ast.Unparen(call.Fun)
	switch f := fun.(type) {
	case *ast.IndexExpr:
		fun = ast.Unparen(f.X)
	case *ast.IndexListExpr:
		fun = ast.Unparen(f.X)
	}
	switch f := fun.(type) {
	case *ast.Ident:
		fn, _ = fl.info.Uses[f].(*types.Func)
	case *ast.SelectorExpr:
		sel := fl.info.Selections[f]
		if sel == nil {
			fn, _ = fl.info.Uses[f.Sel].(*types.Func)
		} else if sel.Kind() == types.MethodVal {
			fn, _ = sel.Obj().(*types.Func)
			firstParam = 1
		}
	}
	return fn, firstParam
}

const (
	largestVariableGoKeepsOnTheStack = 128 << 10
	pointerBytes                     = 8
)

func fitsOnTheStack(t types.Type) bool {
	return atLeastBytes(t) <= largestVariableGoKeepsOnTheStack
}

func atLeastBytes(t types.Type) int64 {
	switch u := t.Underlying().(type) {
	case *types.Array:
		element := atLeastBytes(u.Elem())
		if element > 0 && u.Len() > largestVariableGoKeepsOnTheStack/element {
			return largestVariableGoKeepsOnTheStack + 1
		}
		return u.Len() * element
	case *types.Struct:
		total := int64(0)
		for i := 0; i < u.NumFields() && total <= largestVariableGoKeepsOnTheStack; i++ {
			total += atLeastBytes(u.Field(i).Type())
		}
		return total
	case *types.Basic:
		return types.SizesFor("gc", "amd64").Sizeof(u)
	}
	return pointerBytes
}
