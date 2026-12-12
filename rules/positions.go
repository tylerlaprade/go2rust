package rules

import (
	"fmt"
	"go/ast"
	"go/token"
)

// ---- Positions (translation_rules.md 5).
//
// The rules mark where each statement's Rust starts with its Go
// position, and where each function's body starts and ends. The writer
// turns the marks into a table from the Rust's lines back to Go's
// functions and lines, which runtime.Caller reads, and takes them out of
// the Rust it writes.

// posMark marks the start of a statement's Rust.
func posMark(p token.Pos) string {
	return fmt.Sprintf("/*@P%d*/\n", p)
}

// entryMark marks the start of a function's body: what comes before its
// first statement is the function's own.
func entryMark(body *ast.BlockStmt) string {
	return fmt.Sprintf("/*@E%d*/\n", body.Lbrace)
}

// exitMark marks the end of a function's body. After a function literal
// the Rust is again the function around it, where the literal is; after
// a declared function it is no Go function's.
func exitMark(fn ast.Node) string {
	if lit, ok := fn.(*ast.FuncLit); ok {
		return posMark(lit.Pos())
	}
	return "/*@N*/\n"
}
