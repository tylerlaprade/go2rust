package main

import (
	"syscall"
	"unsafe"
)

var strtod = syscall.NewLazyDLL("msvcrt.dll").NewProc("strtod")

func callStrtod(fn uintptr, s uintptr, p uintptr) float64

func parse(text string) (float64, string) {
	bytes := append([]byte(text), 0)
	var end *byte
	n := callStrtod(strtod.Addr(), uintptr(unsafe.Pointer(&bytes[0])), uintptr(unsafe.Pointer(&end)))
	return n, text[uintptr(unsafe.Pointer(end))-uintptr(unsafe.Pointer(&bytes[0])):]
}
