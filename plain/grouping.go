package plain

import (
	"go/constant"
	"go/token"
	"go/types"
	"strings"
)

func rustPriority(op token.Token) int {
	switch op {
	case token.ILLEGAL, token.STRUCT, token.PERIOD:
		return 12
	case token.ELLIPSIS:
		return 0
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

type rustExpr struct {
	code       string
	op         token.Token
	endsInCast bool
	negative   bool
	record     bool
	lazy       string
}

func atom(code string) rustExpr { return rustExpr{code: code} }

func (x rustExpr) operand(op token.Token, right bool) rustExpr {
	in, out := rustPriority(x.op), rustPriority(op)
	mixed := func(bits, arithmetic int) bool {
		return bits >= rustPriority(token.OR) && bits <= rustPriority(token.SHL) && arithmetic >= rustPriority(token.ADD) && arithmetic <= rustPriority(token.MUL)
	}
	needsAssociation := in == out && (op == token.ELLIPSIS || isComparison(op.String()) || right && in < rustPriority(token.NOT))
	beforeAngle := !right && x.endsInCast && (op == token.LSS || op == token.LEQ || op == token.SHL)
	if x.op == token.STRUCT && op == token.PERIOD || in < out || needsAssociation || mixed(in, out) || mixed(out, in) || beforeAngle {
		return atom("(" + x.code + ")")
	}
	return x
}

func (x rustExpr) condition() string {
	if x.record {
		return "(" + x.code + ")"
	}
	return x.code
}

func (x rustExpr) postfix() string {
	if x.lazy != "" {
		return x.lazy
	}
	return x.operand(token.PERIOD, false).code
}

func (x rustExpr) prefixOperand() string { return x.operand(token.NOT, true).code }

func (x rustExpr) prefix(op string) rustExpr {
	part := x.operand(token.NOT, true)
	if op == "-" && part.negative {
		part = atom("(" + part.code + ")")
	}
	return rustExpr{code: op + part.code, op: token.NOT, negative: op == "-", endsInCast: part.endsInCast, record: part.record}
}

func (x rustExpr) cast(t string) rustExpr {
	part := x.operand(token.TYPE, false)
	return rustExpr{code: part.code + " as " + t, op: token.TYPE, endsInCast: true, record: part.record}
}

func (x rustExpr) field(name string) rustExpr {
	return atom(x.postfix() + "." + name)
}

func (x rustExpr) method(name string, args ...string) rustExpr {
	return atom(x.field(name).code + "(" + strings.Join(args, ", ") + ")")
}

func (x rustExpr) at(index string) rustExpr {
	return atom(x.postfix() + "[" + index + "]")
}

func (x rustExpr) span(to rustExpr, op string) rustExpr {
	return rustExpr{op: token.ELLIPSIS, code: x.operand(token.ELLIPSIS, false).code + op + to.operand(token.ELLIPSIS, true).code}
}

func (x rustExpr) combine(op token.Token, y rustExpr) rustExpr {
	if op == token.AND_NOT {
		op = token.AND
		y = y.prefix("!")
	}
	left, right := x.operand(op, false), y.operand(op, true)
	return rustExpr{op: op, code: left.code + " " + op.String() + " " + right.code, endsInCast: right.endsInCast, record: left.record || right.record}
}

func binary(op token.Token, t types.Type, left, right rustExpr, k constant.Value) rustExpr {
	if wrapsDivision(op, t, k) {
		if op == token.QUO {
			return left.method("wrapping_div", right.code)
		}
		return left.method("wrapping_rem", right.code)
	}
	return left.combine(op, right)
}
