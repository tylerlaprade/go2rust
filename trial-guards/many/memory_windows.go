package main

import (
	"fmt"
	"syscall"
	"unsafe"
)

type counters struct {
	size, faults                                                                 uint32
	peakWorking, working, peakPaged, paged, peakNonPaged, nonPaged, commit, peak uintptr
	private                                                                      uintptr
}

func memory() string {
	c := counters{}
	c.size = uint32(unsafe.Sizeof(c))
	get := syscall.NewLazyDLL("kernel32.dll").NewProc("K32GetProcessMemoryInfo")
	if ok, _, err := get.Call(^uintptr(0), uintptr(unsafe.Pointer(&c)), uintptr(c.size)); ok == 0 {
		return err.Error()
	}
	return fmt.Sprintf("private %d MB, working set %d MB", c.private>>20, c.working>>20)
}
