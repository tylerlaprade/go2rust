//go:build unix

#include "textflag.h"

TEXT ·call(SB),NOSPLIT,$0-56
	JMP	syscall·Syscall(SB)
