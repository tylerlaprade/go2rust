//go:build unix

package main

import (
	"runtime"
	"syscall"
	"unsafe"
)

func thread() uintptr {
	number := uintptr(372)
	if runtime.GOOS == "linux" {
		number = 186
		if runtime.GOARCH == "arm64" {
			number = 178
		}
	}
	id, _, _ := syscall.RawSyscall(number, 0, 0, 0)
	return id
}

func isTheMainThread() bool {
	return runtime.GOOS != "linux" || thread() == uintptr(syscall.Getpid())
}

func named(option uintptr, name *[16]byte) {
	if runtime.GOOS != "linux" {
		return
	}
	number := uintptr(157)
	if runtime.GOARCH == "arm64" {
		number = 167
	}
	if _, _, e := syscall.RawSyscall(number, option, uintptr(unsafe.Pointer(name)), 0); e != 0 {
		panic(e)
	}
}

func nameThread(name string) {
	var text [16]byte
	copy(text[:], name)
	named(15, &text)
}

func threadName() string {
	var text [16]byte
	named(16, &text)
	n := 0
	for text[n] != 0 {
		n++
	}
	return string(text[:n])
}
