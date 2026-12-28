#include "textflag.h"

TEXT ·add(SB), NOSPLIT, $0-24
	MOVQ first+0(FP), SI
	MOVQ count+8(FP), CX
	XORQ AX, AX
next:
	ADDQ (SI), AX
	ADDQ $8, SI
	DECQ CX
	JNZ  next
	MOVQ AX, ret+16(FP)
	RET
