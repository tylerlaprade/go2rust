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

func placed(p token.Pos, rust string) string {
	if isSimple(rust) {
		return rust
	}
	return fmt.Sprintf("/*\x01<%d*/%s/*\x01>*/", p, rust)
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
