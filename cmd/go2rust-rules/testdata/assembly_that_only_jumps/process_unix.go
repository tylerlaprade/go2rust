//go:build unix

package main

import "syscall"

func call(trap, a1, a2, a3 uintptr) (r1, r2 uintptr, err syscall.Errno)

func processID() int {
	id, _, _ := call(syscall.SYS_GETPID, 0, 0, 0)
	return int(id)
}
