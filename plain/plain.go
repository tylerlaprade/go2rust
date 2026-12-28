package plain

import (
	"fmt"
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"math/bits"
	"regexp"
	"slices"
	"strings"
	"unicode/utf8"
)

var Println = types.NewFunc(token.NoPos, nil, "println!", types.NewSignatureType(nil, nil, nil, nil, nil, false))

type need struct {
	pos token.Pos
	why string
}

type check struct {
	info  *types.Info
	needs []need
}

func (c *check) need(at ast.Node, why string) {
	c.needs = append(c.needs, need{at.Pos(), why})
}

func Needs(fset *token.FileSet, info *types.Info, file *ast.File) string {
	c := &check{info: info}
	for _, group := range file.Comments {
		for _, comment := range group.List {
			if directive.MatchString(comment.Text) {
				c.need(comment, "a directive")
			}
		}
	}
	for _, imp := range file.Imports {
		if imp.Path.Value != `"fmt"` || imp.Name != nil {
			c.need(imp, "an import other than fmt")
		}
	}
	functions := map[*types.Func]*ast.FuncDecl{}
	for _, d := range file.Decls {
		switch d := d.(type) {
		case *ast.FuncDecl:
			if f, ok := info.Defs[d.Name].(*types.Func); ok {
				functions[f] = d
			}
			c.function(d)
		case *ast.GenDecl:
			if d.Tok != token.IMPORT {
				c.need(d, "a package "+d.Tok.String())
			}
		default:
			c.need(d, fmt.Sprintf("a %T", d))
		}
	}
	c.calls(functions)
	if len(c.needs) == 0 {
		return ""
	}
	first := slices.MinFunc(c.needs, func(a, b need) int { return int(a.pos - b.pos) })
	return fmt.Sprintf("%s: %s", fset.Position(first.pos), first.why)
}

var directive = regexp.MustCompile(`^(//[a-z0-9]+:[a-z0-9]|//line |/\*line |//export |//\s*\+build )`)

var snakeCase = regexp.MustCompile(`^_*[a-z][a-z0-9]*(_[a-z0-9]+)*_*$`)

func (c *check) name(id *ast.Ident) {
	if id.Name != "_" && !snakeCase.MatchString(id.Name) {
		c.need(id, "a name Rust's compiler warns about")
	}
}

func (c *check) function(d *ast.FuncDecl) {
	switch {
	case d.Recv != nil:
		c.need(d, "a method")
		return
	case d.Type.TypeParams != nil:
		c.need(d, "a type parameter")
		return
	case d.Body == nil:
		c.need(d, "a function without a body")
		return
	case d.Name.Name == "init" || d.Name.Name == "_":
		c.need(d, "a function named "+d.Name.Name)
		return
	}
	c.name(d.Name)
	used := map[types.Object]bool{}
	ast.Inspect(d.Body, func(n ast.Node) bool {
		if id, ok := n.(*ast.Ident); ok {
			used[c.info.Uses[id]] = true
		}
		return true
	})
	for _, field := range d.Type.Params.List {
		c.numberOrBool(field.Type)
		for _, name := range field.Names {
			c.name(name)
			if name.Name != "_" && !used[c.info.Defs[name]] {
				c.need(name, "a parameter that nothing uses")
			}
		}
	}
	if d.Type.Results != nil {
		for _, field := range d.Type.Results.List {
			c.numberOrBool(field.Type)
			if len(field.Names) > 0 {
				c.need(field, "a named result")
			}
		}
	}
	c.statements(d.Body.List)
	c.storedValues(d)
	c.knownOverflow(d)
}

func (c *check) statements(list []ast.Stmt) {
	for i, s := range list {
		c.statement(s)
		if i < len(list)-1 && leaves(s) {
			c.need(list[i+1], "a statement that never runs")
		}
	}
}

func leaves(s ast.Stmt) bool {
	switch s := s.(type) {
	case *ast.ReturnStmt, *ast.BranchStmt:
		return true
	case *ast.BlockStmt:
		return slices.ContainsFunc(s.List, leaves)
	case *ast.IfStmt:
		return s.Else != nil && leaves(s.Body) && leaves(s.Else)
	case *ast.LabeledStmt:
		return leaves(s.Stmt)
	case *ast.ForStmt:
		return s.Cond == nil && !breaks(s.Body)
	}
	return false
}

func breaks(body *ast.BlockStmt) bool {
	found := false
	ast.Inspect(body, func(n ast.Node) bool {
		if b, ok := n.(*ast.BranchStmt); ok && b.Tok == token.BREAK {
			found = true
		}
		return true
	})
	return found
}

func (c *check) statement(s ast.Stmt) {
	switch s := s.(type) {
	case nil, *ast.EmptyStmt:
	case *ast.AssignStmt:
		if len(s.Lhs) != len(s.Rhs) {
			c.need(s, "several results of one call")
			return
		}
		if len(s.Lhs) > 1 {
			c.need(s, "several assignments in one")
		}
		if s.Tok != token.DEFINE && s.Tok != token.ASSIGN {
			c.operator(s, operators[s.Tok], s.Lhs[0])
		}
		for _, x := range slices.Concat(s.Lhs, s.Rhs) {
			c.expression(x)
		}
	case *ast.IncDecStmt:
		op := token.ADD
		if s.Tok == token.DEC {
			op = token.SUB
		}
		c.operator(s, op, s.X)
		c.expression(s.X)
	case *ast.DeclStmt:
		d, ok := s.Decl.(*ast.GenDecl)
		if !ok || d.Tok != token.VAR {
			c.need(s, "a constant or a type")
			return
		}
		for _, spec := range d.Specs {
			spec := spec.(*ast.ValueSpec)
			if len(spec.Values) != 0 && len(spec.Values) != len(spec.Names) {
				c.need(spec, "several results of one call")
				return
			}
			for _, name := range spec.Names {
				c.expression(name)
			}
			for _, value := range spec.Values {
				c.expression(value)
			}
		}
	case *ast.ExprStmt:
		if call, ok := ast.Unparen(s.X).(*ast.CallExpr); ok && c.prints(call) {
			c.printed(call)
			return
		}
		c.expression(s.X)
	case *ast.ReturnStmt:
		if len(s.Results) > 1 {
			c.need(s, "several results")
		}
		for _, x := range s.Results {
			c.expression(x)
		}
	case *ast.BlockStmt:
		c.statements(s.List)
	case *ast.IfStmt:
		c.statement(s.Init)
		c.condition(s.Cond)
		c.statement(s.Body)
		c.statement(s.Else)
	case *ast.ForStmt:
		c.statement(s.Init)
		if s.Cond != nil {
			c.condition(s.Cond)
		}
		c.statement(s.Post)
		c.statement(s.Body)
	case *ast.LabeledStmt:
		c.name(s.Label)
		c.statement(s.Stmt)
	case *ast.BranchStmt:
		if s.Tok != token.BREAK && s.Tok != token.CONTINUE {
			c.need(s, "a "+s.Tok.String())
		}
	default:
		c.need(s, fmt.Sprintf("a %s", strings.TrimPrefix(fmt.Sprintf("%T", s), "*ast.")))
	}
}

func (c *check) condition(x ast.Expr) {
	if c.info.Types[x].Value != nil {
		c.need(x, "a condition that never changes")
	}
	c.expression(x)
}

func (c *check) numberOrBool(x ast.Expr) {
	if !isNumberOrBool(c.info.TypeOf(x)) {
		c.need(x, fmt.Sprintf("a value of type %s", c.info.TypeOf(x)))
	}
}

func isNumberOrBool(t types.Type) bool {
	b, ok := types.Unalias(t).(*types.Basic)
	return ok && b.Info()&(types.IsInteger|types.IsBoolean) != 0
}

func (c *check) expression(x ast.Expr) {
	if id, ok := x.(*ast.Ident); ok {
		if id.Name == "_" {
			return
		}
		if v, ok := c.info.ObjectOf(id).(*types.Var); ok && !isNumberOrBool(v.Type()) {
			c.need(id, fmt.Sprintf("a value of type %s", v.Type()))
		}
		if c.info.Defs[id] != nil {
			c.name(id)
		}
		return
	}
	switch x := x.(type) {
	case *ast.ParenExpr:
		c.expression(x.X)
	case *ast.BasicLit:
		c.numberOrBool(x)
	case *ast.UnaryExpr:
		switch x.Op {
		case token.SUB:
			if c.info.Types[x].Value == nil {
				c.operator(x, token.SUB, x.X)
			}
		case token.ADD, token.XOR, token.NOT:
		default:
			c.need(x, "the operator "+x.Op.String())
		}
		c.expression(x.X)
	case *ast.BinaryExpr:
		if c.info.Types[x].Value == nil {
			c.operator(x, x.Op, x.X)
			c.limit(x, x.X)
			c.limit(x, x.Y)
		}
		c.expression(x.X)
		c.expression(x.Y)
	case *ast.CallExpr:
		if c.info.Types[ast.Unparen(x.Fun)].IsType() {
			c.numberOrBool(x)
		} else if id, ok := ast.Unparen(x.Fun).(*ast.Ident); !ok {
			c.need(x, "a call of something other than a function here")
			return
		} else if _, ok := c.info.Uses[id].(*types.Func); !ok {
			c.need(x, "a call of "+id.Name)
			return
		}
		for _, arg := range x.Args {
			c.expression(arg)
		}
	default:
		c.need(x, fmt.Sprintf("a %s", strings.TrimPrefix(fmt.Sprintf("%T", x), "*ast.")))
	}
}

var operators = map[token.Token]token.Token{
	token.ADD_ASSIGN: token.ADD, token.SUB_ASSIGN: token.SUB, token.MUL_ASSIGN: token.MUL,
	token.QUO_ASSIGN: token.QUO, token.REM_ASSIGN: token.REM,
	token.AND_ASSIGN: token.AND, token.OR_ASSIGN: token.OR, token.XOR_ASSIGN: token.XOR,
	token.SHL_ASSIGN: token.SHL, token.SHR_ASSIGN: token.SHR, token.AND_NOT_ASSIGN: token.AND_NOT,
}

func (c *check) operator(at ast.Node, op token.Token, left ast.Expr) {
	switch op {
	case token.QUO, token.REM, token.SHL, token.SHR:
		c.need(at, "the operator "+op.String())
	case token.SUB:
		if b, ok := types.Unalias(c.info.TypeOf(left)).(*types.Basic); ok && b.Info()&types.IsUnsigned != 0 {
			c.need(at, "a subtraction that can go below zero")
		}
	case token.ADD, token.MUL, token.AND, token.OR, token.XOR, token.AND_NOT, token.LAND, token.LOR,
		token.EQL, token.NEQ, token.LSS, token.LEQ, token.GTR, token.GEQ:
	default:
		c.need(at, "the operator "+op.String())
	}
}

func (c *check) limit(compare *ast.BinaryExpr, side ast.Expr) {
	switch compare.Op {
	case token.LSS, token.LEQ, token.GTR, token.GEQ:
	default:
		return
	}
	tv := c.info.Types[side]
	b, ok := types.Unalias(tv.Type).(*types.Basic)
	if !ok || tv.Value == nil || tv.Value.Kind() != constant.Int {
		return
	}
	width, unsigned := widthOf(b)
	magnitude := constant.BitLen(tv.Value)
	if unsigned && (magnitude == 0 || magnitude == width) || !unsigned && magnitude >= width-1 {
		c.need(compare, "a comparison with a type's limit")
	}
}

func widthOf(b *types.Basic) (width int, unsigned bool) {
	switch b.Kind() {
	case types.Int8:
		return 8, false
	case types.Int16:
		return 16, false
	case types.Int32, types.UntypedRune:
		return 32, false
	case types.Uint8:
		return 8, true
	case types.Uint16:
		return 16, true
	case types.Uint32:
		return 32, true
	case types.Uint, types.Uint64, types.Uintptr:
		return 64, true
	default:
		return 64, false
	}
}

func widthIfUnsigned(t types.Type) int {
	if b, ok := types.Unalias(t).(*types.Basic); ok && b.Info()&types.IsUnsigned != 0 {
		width, _ := widthOf(b)
		return width
	}
	return 0
}

func (c *check) prints(call *ast.CallExpr) bool {
	sel, ok := ast.Unparen(call.Fun).(*ast.SelectorExpr)
	if !ok {
		return false
	}
	f, ok := c.info.Uses[sel.Sel].(*types.Func)
	return ok && f.FullName() == "fmt.Println"
}

func (c *check) printed(call *ast.CallExpr) {
	if call.Ellipsis.IsValid() {
		c.need(call, "a list of values to print")
	}
	for _, arg := range call.Args {
		if v := c.info.Types[arg].Value; v != nil && v.Kind() == constant.String {
			if !isString(c.info.TypeOf(arg)) || !utf8.ValidString(constant.StringVal(v)) {
				c.need(arg, "text that isn't valid UTF-8")
			}
			continue
		}
		c.expression(arg)
	}
}

func isString(t types.Type) bool {
	b, ok := types.Unalias(t).(*types.Basic)
	return ok && b.Info()&types.IsString != 0
}

func (c *check) knownOverflow(d *ast.FuncDecl) {
	longest, sums, products := 1, 0, 0
	narrowest := 64
	arithmetic := func(op token.Token, x ast.Expr) {
		b, ok := types.Unalias(c.info.TypeOf(x)).(*types.Basic)
		if !ok || b.Info()&types.IsInteger == 0 {
			return
		}
		switch op {
		case token.ADD, token.SUB:
			sums++
		case token.MUL:
			products++
		default:
			return
		}
		width, unsigned := widthOf(b)
		if !unsigned {
			width--
		}
		narrowest = min(narrowest, width)
	}
	ast.Inspect(d.Body, func(n ast.Node) bool {
		if x, ok := n.(ast.Expr); ok {
			if v := c.info.Types[x].Value; v != nil {
				if v.Kind() == constant.Int {
					longest = max(longest, constant.BitLen(v))
				}
				return false
			}
		}
		switch n := n.(type) {
		case *ast.BinaryExpr:
			arithmetic(n.Op, n)
		case *ast.UnaryExpr:
			arithmetic(n.Op, n)
			if n.Op == token.XOR {
				longest = max(longest, widthIfUnsigned(c.info.TypeOf(n)))
				sums++
			}
		case *ast.AssignStmt:
			arithmetic(operators[n.Tok], n.Lhs[0])
		case *ast.IncDecStmt:
			arithmetic(token.ADD, n.X)
		case *ast.CallExpr:
			if len(n.Args) == 1 && c.info.Types[ast.Unparen(n.Fun)].IsType() && widthIfUnsigned(c.info.TypeOf(n.Args[0])) == 0 {
				longest = max(longest, widthIfUnsigned(c.info.TypeOf(n)))
			}
		}
		return true
	})
	if sums+products == 0 {
		return
	}
	if products > bits.Len(uint(narrowest)) || (longest+sums)<<products > narrowest {
		c.need(d, "arithmetic on constants that could overflow")
	}
}

func (c *check) calls(functions map[*types.Func]*ast.FuncDecl) {
	const calling, done = 1, 2
	state := map[*types.Func]int{}
	var visit func(f *types.Func)
	visit = func(f *types.Func) {
		state[f] = calling
		ast.Inspect(functions[f].Body, func(n ast.Node) bool {
			id, ok := n.(*ast.Ident)
			if !ok {
				return true
			}
			called, ok := c.info.Uses[id].(*types.Func)
			if !ok || functions[called] == nil {
				return true
			}
			switch state[called] {
			case calling:
				c.need(id, "a function that calls itself")
			case 0:
				visit(called)
			}
			return true
		})
		state[f] = done
	}
	for f, d := range functions {
		if f.Name() == "main" && d.Body != nil {
			visit(f)
		}
	}
	for f, d := range functions {
		if state[f] == 0 {
			c.need(d, "a function that nothing calls")
		}
	}
}

func Print(info *types.Info, file *ast.File) {
	c := &check{info: info}
	ast.Inspect(file, func(n ast.Node) bool {
		if call, ok := n.(*ast.CallExpr); ok && c.prints(call) {
			id := &ast.Ident{NamePos: call.Fun.Pos(), Name: Println.Name()}
			info.Uses[id] = Println
			info.Types[id] = types.TypeAndValue{Type: Println.Type()}
			call.Fun = id
		}
		return true
	})
}

func Wraps(info *types.Info, file *ast.File) bool {
	found := false
	ast.Inspect(file, func(n ast.Node) bool {
		switch n := n.(type) {
		case *ast.IncDecStmt:
			found = true
		case *ast.AssignStmt:
			found = found || slices.Contains([]token.Token{token.ADD_ASSIGN, token.SUB_ASSIGN, token.MUL_ASSIGN}, n.Tok)
		case *ast.BinaryExpr:
			found = found || info.Types[n].Value == nil && slices.Contains([]token.Token{token.ADD, token.SUB, token.MUL}, n.Op)
		case *ast.UnaryExpr:
			found = found || info.Types[n].Value == nil && n.Op == token.SUB
		}
		return true
	})
	return found
}
