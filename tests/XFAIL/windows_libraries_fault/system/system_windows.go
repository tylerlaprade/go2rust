package system

import (
	"fmt"
	"syscall"
)

const Nowhere = "a call to nowhere"

var ntdll = syscall.NewLazyDLL("ntdll.dll")

func ReadsWritesOrRuns(name string) {
	if name == Nowhere {
		syscall.SyscallN(16)
		return
	}
	ntdll.NewProc(name).Call(16, 16, 16)
}

func AsOnWindows(report string, err error, _, _ string) string {
	return fmt.Sprintf("%v .\n%s", err, report)
}
