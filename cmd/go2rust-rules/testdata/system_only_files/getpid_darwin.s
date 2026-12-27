#include "textflag.h"

TEXT libc_getpid_trampoline<>(SB),NOSPLIT,$0-0
	JMP	libc_getpid(SB)
GLOBL	·libc_getpid_trampoline_addr(SB), RODATA, $8
DATA	·libc_getpid_trampoline_addr(SB)/8, $libc_getpid_trampoline<>(SB)
