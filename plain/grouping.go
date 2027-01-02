package plain

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"slices"
)

func rustPriority(op token.Token) int {
	switch op {
	case token.LOR:
		return 1
	case token.LAND:
		return 2
	case token.EQL, token.NEQ, token.LSS, token.LEQ, token.GTR, token.GEQ:
		return 3
	case token.OR:
		return 4
	case token.XOR:
		return 5
	case token.AND, token.AND_NOT:
		return 6
	case token.SHL, token.SHR:
		return 7
	case token.ADD, token.SUB:
		return 8
	case token.MUL, token.QUO, token.REM:
		return 9
	case token.TYPE:
		return 10
	case token.NOT:
		return 11
	default:
		panic("unknown Rust operation " + op.String())
	}
}

func wrapsDivision(op token.Token, t types.Type, k constant.Value) bool {
	return (op == token.QUO || op == token.REM) && is(t, types.IsInteger) && !is(t, types.IsUnsigned) && (k == nil || constant.Sign(k) < 0)
}

func (e *writer) grouped(x ast.Expr, op token.Token, text string) string {
	if e.needsGroup(x, op) {
		return "(" + text + ")"
	}
	return text
}

func (e *writer) beforeAngle(x ast.Expr) bool {
	for {
		p, ok := e.parents[x].(*ast.BinaryExpr)
		if !ok {
			return false
		}
		if p.X == x {
			return p.Op == token.LSS || p.Op == token.LEQ || p.Op == token.SHL
		}
		x = p
	}
}

func (e *writer) needsGroup(x ast.Expr, op token.Token) bool {
	switch p := e.parents[x].(type) {
	case *ast.ReturnStmt, *ast.ValueSpec, *ast.KeyValueExpr, *ast.CompositeLit, *ast.ParenExpr:
		return false
	case *ast.AssignStmt:
		if p.Tok == token.DEFINE || p.Tok == token.ASSIGN {
			return false
		}
		id, ok := p.Lhs[0].(*ast.Ident)
		return !ok || e.shared(e.object(id)) || p.Tok == token.AND_NOT_ASSIGN || p.Tok == token.QUO_ASSIGN || p.Tok == token.REM_ASSIGN || is(e.typ(x), types.IsString)
	case *ast.CaseClause:
		return op == token.STRUCT || rustPriority(op) <= rustPriority(token.EQL)
	case nil:
		return op != token.EQL
	case *ast.SwitchStmt:
		return op == token.STRUCT || is(e.typ(x), types.IsString)
	case *ast.IfStmt, *ast.ForStmt:
		return op == token.STRUCT
	case *ast.UnaryExpr:
		return op != token.STRUCT || p.Op != token.AND
	case *ast.CallExpr:
		if e.builtin(p) == "print" || e.builtin(p) == "println" {
			return false
		}
		if e.TypesInfo.Types[p.Fun].IsType() {
			return true
		}
		if e.ownFunction(e.callee(p)) {
			return e.lent[e.parameter(p, x)] && op != token.STRUCT
		}
		if e.printsText(p) {
			return is(e.typ(x), types.IsString) || slices.ContainsFunc(p.Args, e.byteValue)
		}
		if op == token.TYPE && e.TypesInfo.Types[x].Value != nil && e.namedConstant(x) != nil {
			return false
		}
		name := e.functionName(p)
		return name != "math/rand.Intn" && name != "math/rand.Rand.Intn"
	case *ast.BinaryExpr:
		if op == token.STRUCT || is(e.typ(x), types.IsString) || p.Op == token.AND_NOT && p.Y == x {
			return true
		}
		if wrapsDivision(p.Op, e.typ(p.X), e.TypesInfo.Types[p.Y].Value) {
			return p.X == x
		}
		if op == token.TYPE && e.beforeAngle(x) {
			return true
		}
		inner, outer := rustPriority(op), rustPriority(p.Op)
		if inner >= 4 && inner <= 7 && outer >= 8 || outer >= 4 && outer <= 7 && inner >= 8 && inner <= 9 {
			return true
		}
		return inner < outer || inner == outer && (p.Y == x || isComparison(p.Op.String()))
	}
	return true
}
