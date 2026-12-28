package main

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestFunctionsWhoseAssemblyOnlyJumps(t *testing.T) {
	a := readAssembly(`
#include "textflag.h"
// TEXT ·Commented(SB),NOSPLIT,$0
//	JMP	syscall·Commented(SB)
TEXT ·Call(SB),NOSPLIT,$0-56 // the call
	JMP	syscall·Syscall(SB)
TEXT	·Branch(SB),NOSPLIT,$0-56

	B	internal∕abi·Named(SB)
TEXT ·Own(SB),NOSPLIT,$0
	JMP	·other(SB)
TEXT ·ToAssembly<ABIInternal>(SB),NOSPLIT,$0
	B	·assembled(SB)
TEXT ·assembled(SB),NOSPLIT,$16
	MOVD	R0, R19
	RET
TEXT ·Dotted(SB),NOSPLIT,$0
	JMP	example·com∕lib·Do(SB)
TEXT ·Works(SB),NOSPLIT,$0
	MOVQ	$1, AX
	JMP	syscall·Syscall(SB)
TEXT ·Conditional(SB),NOSPLIT,$0
#ifdef GOAMD64_v3
	JMP	·fast(SB)
#endif
TEXT ·Local(SB),NOSPLIT,$0
	JMP	helper<>(SB)
TEXT ·InC(SB),NOSPLIT,$0
	JMP	libc_open(SB)
TEXT libc_open_trampoline<>(SB),NOSPLIT,$0-0
	JMP	libc_open(SB)
GLOBL	·libc_open_trampoline_addr(SB), RODATA, $8
DATA	·libc_open_trampoline_addr(SB)/8, $libc_open_trampoline<>(SB)
`)
	for function, want := range map[string]string{
		"Commented":   "",
		"Call":        "syscall.Syscall",
		"Branch":      "internal/abi.Named",
		"Own":         "here.other",
		"ToAssembly":  "",
		"Dotted":      "example.com/lib.Do",
		"Works":       "",
		"Conditional": "",
		"Local":       "",
		"InC":         "",
		"Missing":     "",
	} {
		if got := a.goFunctionBehind(function, "here"); got != want {
			t.Errorf("%s jumps to %q, want %q", function, got, want)
		}
	}
	if to := a.jumps[a.addresses["libc_open_trampoline_addr"]]; to != "libc_open" {
		t.Errorf("libc_open_trampoline_addr holds the address of %q", to)
	}
}

func TestFunctionsWhoseAssemblyOnlyCallsC(t *testing.T) {
	const (
		declared = "func call(fn uintptr, s uintptr, p uintptr) float64"
		body     = "MOVD	fn+0(FP), R2\nMOVD	s+8(FP), R0 // text\nMOVD	p+16(FP), R1\nCALL	R2\nFMOVD	F0, ret+24(FP)\nRET\n"
	)
	changed := func(from, to string) string {
		if !strings.Contains(body, from) {
			t.Fatalf("the assembly has no %q", from)
		}
		return strings.Replace(body, from, to, 1)
	}
	for _, test := range []struct {
		name, declared, body string
		want                 bool
	}{
		{"as in libc", declared, body, true},
		{"parameters declared together", "func call(fn, s, p uintptr) float64", body, true},
		{"a named result", "func call(fn, s, p uintptr) (n float64)", changed("ret+24", "n+24"), true},
		{"a named result under another name", "func call(fn, s, p uintptr) (n float64)", body, false},
		{"arguments the other way round", declared, changed("s+8(FP), R0", "s+8(FP), R1"), false},
		{"parameters in another order", "func call(fn, p, s uintptr) float64", body, false},
		{"another offset", declared, changed("p+16", "p+8"), false},
		{"one instruction more", declared, changed("CALL", "ADD	$1, R0\nCALL"), false},
		{"one instruction less", declared, changed("MOVD	p+16(FP), R1\n", ""), false},
		{"a condition", declared, "#ifdef GOEXPERIMENT_x\n" + body + "#endif\n", false},
		{"half of the result", declared, changed("FMOVD", "FMOVS"), false},
		{"an integer result", "func call(fn, s, p uintptr) uint64", body, false},
		{"no result", "func call(fn, s, p uintptr)", body, false},
		{"another type of parameter", "func call(fn uintptr, s, p int32) float64", body, false},
		{"one parameter more", "func call(fn, s, p, q uintptr) float64", body, false},
	} {
		f, err := parser.ParseFile(token.NewFileSet(), "p.go", "package p\n"+test.declared, 0)
		if err != nil {
			t.Fatal(err)
		}
		a := readAssembly("TEXT ·before(SB), NOSPLIT, $0\n	RET\nTEXT ·call(SB), NOSPLIT, $0\n" + test.body)
		if got := a.onlyCallsC(f.Decls[0].(*ast.FuncDecl)); got != test.want {
			t.Errorf("%s: only calls C is %v, want %v", test.name, got, test.want)
		}
	}
}

func TestTheCallOfCInAProgram(t *testing.T) {
	out, cache := t.TempDir(), t.TempDir()
	if err := run("testdata/assembly_that_calls_c", out, "../../rt", cache, []string{"windows/arm64"}, true); err != nil {
		t.Fatal(err)
	}
	var text strings.Builder
	if err := filepath.WalkDir(out, func(path string, _ os.DirEntry, err error) error {
		if err != nil || filepath.Ext(path) != ".rs" {
			return err
		}
		source, err := os.ReadFile(path)
		text.Write(source)
		return err
	}); err != nil {
		t.Fatal(err)
	}
	if want := "gort::float_from_c(r#fn, s, p)"; !strings.Contains(text.String(), want) {
		t.Errorf("the translation has no %s:\n%s", want, text.String())
	}
}
