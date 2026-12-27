package main

import (
	"fmt"
	"os"
	"syscall"
	_ "unsafe"
)

//go:cgo_import_dynamic libc_getpid getpid "/usr/lib/libSystem.B.dylib"

var libc_getpid_trampoline_addr uintptr

//go:linkname syscall_syscall6 syscall.syscall6
func syscall_syscall6(fn, a1, a2, a3, a4, a5, a6 uintptr) (r1, r2 uintptr, err syscall.Errno)

func system() string {
	if id, _, err := syscall_syscall6(libc_getpid_trampoline_addr, 0, 0, 0, 0, 0, 0); err != 0 || int(id) != os.Getpid() {
		return fmt.Sprint("getpid gave ", id, " and ", err)
	}
	name, err := syscall.Sysctl("kern.ostype")
	if err != nil {
		return err.Error()
	}
	return name
}
