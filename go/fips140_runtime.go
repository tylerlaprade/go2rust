package main

import (
	"go/ast"
	"strings"
)

// crypto/internal/fips140, translated from source, leaves three functions
// to the runtime. getIndicator and setIndicator read and write the FIPS
// 140-3 service indicator, which the runtime keeps per goroutine: a
// goroutine runs on a thread of its own, so the indicator is a thread-local
// value (generateGoFips140Indicator). fatal ends the program after a failed
// self-test, as the runtime's fatal does for sync.

// writeFips140RuntimeHookBody writes the body of one of fips140's runtime
// functions, or reports false for any other function.
func writeFips140RuntimeHookBody(out *strings.Builder, fn *ast.FuncDecl, indent string) bool {
	switch fn.Name.Name {
	case "getIndicator":
		NeedGoFips140Indicator()
		out.WriteString(indent)
		out.WriteString("go_fips140_get_indicator()\n")
		return true
	case "setIndicator":
		NeedGoFips140Indicator()
		out.WriteString(indent)
		out.WriteString("go_fips140_set_indicator((*")
		out.WriteString(RustLocalIdent(functionParamName(fn, 0, "__arg0")))
		WriteBorrowMethod(out, false)
		out.WriteString(".as_ref().unwrap()).clone());\n")
		return true
	case "fatal":
		paramName := RustLocalIdent(functionParamName(fn, 0, "__arg0"))
		out.WriteString(indent)
		out.WriteString("let __message = { let __arg_holder = ")
		out.WriteString(paramName)
		out.WriteString(".clone(); let __arg_guard = __arg_holder")
		WriteBorrowMethod(out, false)
		out.WriteString("; (*__arg_guard.as_ref().unwrap()).clone() };\n")
		out.WriteString(indent)
		out.WriteString("panic!(\"{}\", __message);\n")
		return true
	}
	return false
}

func generateGoFips140Indicator(out *strings.Builder) {
	out.WriteString(`
thread_local! {
    static GO_FIPS140_INDICATOR: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}

fn go_fips140_get_indicator() -> u8 {
    GO_FIPS140_INDICATOR.with(|indicator| indicator.get())
}

fn go_fips140_set_indicator(value: u8) {
    GO_FIPS140_INDICATOR.with(|indicator| indicator.set(value));
}
`)
}
