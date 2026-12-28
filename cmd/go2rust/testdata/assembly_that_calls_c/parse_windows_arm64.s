#include "textflag.h"

TEXT ·callStrtod(SB), NOSPLIT, $0
	MOVD	fn+0(FP), R2
	MOVD	s+8(FP), R0
	MOVD	p+16(FP), R1
	CALL	R2
	FMOVD	F0, ret+24(FP)
	RET
