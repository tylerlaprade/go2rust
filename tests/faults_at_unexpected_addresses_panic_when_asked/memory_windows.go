package main

import (
	"syscall"
	"unsafe"
)

const (
	memCommit     = 0x1000
	memReserve    = 0x2000
	pageNoAccess  = 0x01
	pageReadWrite = 0x04
)

var (
	kernel32       = syscall.NewLazyDLL("kernel32.dll")
	virtualAlloc   = kernel32.NewProc("VirtualAlloc")
	virtualProtect = kernel32.NewProc("VirtualProtect")
)

func mapped(size int) []byte {
	p, _, err := virtualAlloc.Call(0, uintptr(size), memCommit|memReserve, pageReadWrite)
	if p == 0 {
		panic(err)
	}
	return unsafe.Slice((*byte)(unsafe.Pointer(p)), size)
}

func forbid(b []byte) {
	var before uint32
	done, _, err := virtualProtect.Call(uintptr(unsafe.Pointer(&b[0])), uintptr(len(b)), pageNoAccess, uintptr(unsafe.Pointer(&before)))
	if done == 0 {
		panic(err)
	}
}
