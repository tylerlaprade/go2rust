package rules

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"strings"
)

// ---- Positions (translation_rules.md 5).
//
// The rules mark where each statement's Rust starts with its Go
// position, and where each function's body starts and ends. The writer
// turns the marks into a table from the Rust's lines back to Go's
// functions and lines, which runtime.Caller reads, and takes them out of
// the Rust it writes. A mark is a comment that starts with the control
// character U+0001, which no Rust the rules write from a Go string can
// hold: a string literal escapes it.

// posMark marks the start of a statement's Rust.
func posMark(p token.Pos) string {
	return fmt.Sprintf("/*\x01P%d*/\n", p)
}

func RangesOverFunc(info *types.Info, s *ast.RangeStmt) bool {
	_, ok := core(info.TypeOf(s.X)).(*types.Signature)
	return ok
}

func YieldedValues(info *types.Info, s *ast.RangeStmt) int {
	sequence, ok := core(info.TypeOf(s.X)).(*types.Signature)
	if !ok {
		return 0
	}
	yield, ok := core(sequence.Params().At(0).Type()).(*types.Signature)
	if !ok {
		return 0
	}
	return yield.Params().Len()
}

func placed(p token.Pos, rust string) string {
	if !p.IsValid() || isSimple(rust) {
		return rust
	}
	return fmt.Sprintf("/*\x01<%d*/%s/*\x01>*/", p, rust)
}

func exprPos(x ast.Expr) token.Pos {
	switch x := x.(type) {
	case *ast.BinaryExpr:
		return x.OpPos
	case *ast.CallExpr:
		return x.Lparen
	case *ast.SelectorExpr:
		return x.X.End()
	case *ast.IndexExpr:
		return x.Lbrack
	case *ast.IndexListExpr:
		return x.Lbrack
	case *ast.SliceExpr:
		return x.Lbrack
	case *ast.CompositeLit:
		return x.Lbrace
	case *ast.TypeAssertExpr:
		return x.X.End()
	}
	return x.Pos()
}

func (e *Emitter) accessPos(place ast.Expr) token.Pos {
	switch x := place.(type) {
	case *ast.ParenExpr:
		return e.accessPos(x.X)
	case *ast.StarExpr:
		return exprPos(x)
	case *ast.SelectorExpr:
		if sel := e.facts.Types.Selections[x]; sel != nil {
			return e.fieldPos(x.X, sel.Index())
		}
	case *ast.IndexExpr:
		if _, ok := core(e.typeOf(x.X)).(*types.Array); ok {
			return e.accessPos(x.X)
		}
		return exprPos(x)
	}
	return token.NoPos
}

func (e *Emitter) fieldPos(base ast.Expr, indexes []int) token.Pos {
	if isPointer(e.typeOf(base)) || e.hasPointerHop(base, indexes) {
		return base.End()
	}
	return e.accessPos(base)
}

func (e *Emitter) readAt(place ast.Expr, root, path string, t types.Type) string {
	return placed(e.accessPos(place), e.readPlace(root, path, t))
}

func (e *Emitter) writeAt(place ast.Expr, root, path, value string) string {
	return placed(e.accessPos(place), e.writePlace(root, path, value))
}

func (e *Emitter) addrAt(place ast.Expr, root, path string) string {
	return placed(e.accessPos(place), e.addrPlace(root, path))
}

func unplaced(rust string) string {
	var b strings.Builder
	for {
		before, mark, found := strings.Cut(rust, "/*\x01")
		b.WriteString(before)
		if !found {
			return b.String()
		}
		_, rust, _ = strings.Cut(mark, "*/")
	}
}

func placedLiteral(rust string) string {
	return "/*\x01{*/" + rust + "/*\x01}*/"
}

func returnThroughDefers(p token.Pos) string {
	return fmt.Sprintf("/*\x01R%d*/\nreturn gort::panic::run_defers_at_return(defers);\n", p)
}

// entryMark marks the start of a function's body: what comes before its
// first statement is the function's own.
func entryMark(body *ast.BlockStmt) string {
	return fmt.Sprintf("/*\x01E%d*/\n", body.Lbrace)
}

const noFunctionMark = "/*\x01N*/\n"

func commentMark(p token.Pos) string {
	return fmt.Sprintf("/*\x01C%d*/\n", p)
}

func docMark(p token.Pos) string {
	return fmt.Sprintf("/*\x01D%d*/\n", p)
}

func packageMark(p token.Pos) string {
	return fmt.Sprintf("/*\x01H%d*/\n", p)
}

func trailingMark(from, to token.Pos) string {
	return fmt.Sprintf("/*\x01T%d:%d*/\n", from, to)
}

func trailingAboveMark(from, to token.Pos) string {
	return fmt.Sprintf("/*\x01U%d:%d*/\n", from, to)
}
