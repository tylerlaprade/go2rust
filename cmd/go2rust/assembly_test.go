package main

import "testing"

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
