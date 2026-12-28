#include "textflag.h"

TEXT ·add(SB), NOSPLIT, $0-24
	MOVD first+0(FP), R0
	MOVD count+8(FP), R1
	MOVD ZR, R2
next:
	MOVD.P 8(R0), R3
	ADD    R3, R2
	SUBS   $1, R1
	BNE    next
	MOVD R2, ret+16(FP)
	RET
