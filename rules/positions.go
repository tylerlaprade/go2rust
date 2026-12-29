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

func placedAcross(steps []token.Pos, rust string) string {
	if len(steps) == 0 || isSimple(rust) {
		return rust
	}
	at := make([]string, len(steps))
	for i, p := range steps {
		at[i] = fmt.Sprint(int(p))
	}
	return "/*\x01<" + strings.Join(at, ",") + "*/" + rust + "/*\x01>*/"
}

func startingAlso(p token.Pos, rust string) string {
	start := len(rust) - len(strings.TrimLeft(rust, " \n([{*&-!|<"))
	mark, rest, found := strings.Cut(rust[start:], "*/")
	if !found || !strings.HasPrefix(mark, "/*\x01<") {
		return rust
	}
	return rust[:start] + mark + fmt.Sprintf(",%d*/", p) + startingAlso(p, rest)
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

func (e *Emitter) accessPositions(place ast.Expr) []token.Pos {
	switch x := place.(type) {
	case *ast.ParenExpr:
		return e.accessPositions(x.X)
	case *ast.StarExpr:
		return []token.Pos{exprPos(x)}
	case *ast.SelectorExpr:
		if sel := e.facts.Types.Selections[x]; sel != nil {
			return e.fieldPositions(x.X, sel.Index())
		}
	case *ast.IndexExpr:
		before := e.basePositions(x.X)
		if _, ok := core(e.typeOf(x.X)).(*types.Array); ok && e.facts.Types.Types[x.Index].Value != nil {
			return before
		}
		return append(before, exprPos(x))
	}
	return nil
}

func (e *Emitter) basePositions(base ast.Expr) []token.Pos {
	if !e.isAddressable(base) || isTypeParam(e.typeOf(base)) {
		return nil
	}
	return e.accessPositions(base)
}

func (e *Emitter) fieldPositions(base ast.Expr, indexes []int) []token.Pos {
	before := e.basePositions(base)
	if isPointer(e.typeOf(base)) || e.hasPointerHop(base, indexes) {
		return append(before, base.End())
	}
	return before
}

func (e *Emitter) readAt(place ast.Expr, root, path string, t types.Type) string {
	return placedAcross(e.accessPositions(place), e.readPlace(root, path, t)+e.mapMark(place))
}

func (e *Emitter) writeAt(place ast.Expr, root, path, value string) string {
	return placedAcross(e.accessPositions(place), e.writePlace(root, path, value)+e.mapMark(place))
}

func (e *Emitter) mapMark(place ast.Expr) string {
	if _, ok := e.mapIndex(place); ok {
		return MapMark
	}
	return ""
}

func (e *Emitter) addrAt(place ast.Expr, root, path string) string {
	return placedAcross(e.accessPositions(place), e.addrPlace(root, path))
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

// entryMark marks the start of a function's body: what comes before its
// first statement is the function's own.
func entryMark(body *ast.BlockStmt) string {
	return fmt.Sprintf("/*\x01E%d*/\n", body.Lbrace)
}

// literalNameMark stands for a function literal's name in a string:
// (*pkg/path.T).M.func1.
func literalNameMark(body *ast.BlockStmt) string {
	return fmt.Sprintf("\x01A%d\x01", body.Lbrace)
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

// argumentsMarked marks where each argument of a call starts and ends,
// and where the list does.
func argumentsMarked(x *ast.CallExpr) func(int, string) string {
	return func(i int, text string) string {
		a := x.Args[i]
		text = fmt.Sprintf("/*\x01A%d*/%s/*\x01B%d:%d*/", a.Pos(), text, a.Pos(), a.End())
		if i == len(x.Args)-1 {
			text += fmt.Sprintf("/*\x01Z%d*/", x.Rparen)
		}
		return text
	}
}

func asWritten(_ int, text string) string {
	return text
}

func trailingAboveMark(from, to token.Pos) string {
	return fmt.Sprintf("/*\x01U%d:%d*/\n", from, to)
}
