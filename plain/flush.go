package plain

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"slices"
	"strings"
)

func (e *writer) lineFollows(c *ast.CallExpr) bool {
	stmt, ok := e.parents[c].(ast.Stmt)
	if !ok {
		return false
	}
	for {
		block, inside := e.parents[stmt].(*ast.BlockStmt)
		if !inside {
			return false
		}
		for _, next := range block.List[slices.Index(block.List, stmt)+1:] {
			if !e.onlyPrints(next) {
				return false
			}
			if expr, ok := next.(*ast.ExprStmt); ok {
				call := expr.X.(*ast.CallExpr)
				if e.functionName(call) == "fmt.Println" {
					return true
				}
				if e.functionName(call) == "fmt.Printf" && strings.HasSuffix(constant.StringVal(e.TypesInfo.Types[call.Args[0]].Value), "\n") {
					return true
				}
			}
		}
		switch up := e.parents[block].(type) {
		case *ast.RangeStmt:
			if _, list := e.typ(up.X).Underlying().(*types.Slice); !list || !e.onlyPrints(block) {
				return false
			}
			stmt = up
		case *ast.IfStmt:
			stmt = up
		default:
			return false
		}
	}
}

func (e *writer) onlyPrints(stmt ast.Stmt) bool {
	switch s := stmt.(type) {
	case *ast.BlockStmt:
		for _, child := range s.List {
			if !e.onlyPrints(child) {
				return false
			}
		}
		return true
	case *ast.IfStmt:
		return s.Init == nil && e.printOperand(s.Cond) && e.onlyPrints(s.Body) && (s.Else == nil || e.onlyPrints(s.Else))
	case *ast.ExprStmt:
		c, ok := s.X.(*ast.CallExpr)
		if !ok {
			return false
		}
		switch e.functionName(c) {
		case "fmt.Printf", "fmt.Println", "fmt.Print":
		default:
			return false
		}
		for _, x := range c.Args {
			if !e.printOperand(x) {
				return false
			}
		}
		return true
	}
	return false
}

func (e *writer) printOperand(x ast.Expr) bool {
	if e.TypesInfo.Types[x].Value != nil {
		return true
	}
	switch v := ast.Unparen(x).(type) {
	case *ast.Ident:
		_, ok := e.typ(v).Underlying().(*types.Basic)
		return ok && !e.raw[e.object(v)]
	case *ast.CallExpr:
		return e.builtin(v) == "len" && e.object(v.Args[0]) != nil
	case *ast.BinaryExpr:
		switch v.Op {
		case token.EQL, token.NEQ, token.LEQ, token.LSS, token.GTR, token.GEQ:
			return e.printOperand(v.X) && e.printOperand(v.Y)
		case token.SUB:
			return e.builtin(v.X) == "len" && e.printOperand(v.X) && e.between(v.Y, 1, 1)
		}
	}
	return false
}
