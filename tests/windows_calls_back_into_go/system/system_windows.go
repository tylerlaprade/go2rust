package system

import (
	"fmt"
	"syscall"
	"unsafe"
)

const stackSizeIsAReservation = 0x10000

var (
	kernel32           = syscall.NewLazyDLL("kernel32.dll")
	enumTimeFormats    = kernel32.NewProc("EnumTimeFormatsEx")
	createThread       = kernel32.NewProc("CreateThread")
	getExitCodeThread  = kernel32.NewProc("GetExitCodeThread")
	getCurrentThreadID = kernel32.NewProc("GetCurrentThreadId")
	callItsArgument    = syscall.NewCallback(func(_ *uint16, f *func()) uintptr {
		(*f)()
		return 0
	})
)

func Call(f any, words ...uintptr) uintptr {
	address := syscall.NewCallback(f)
	if address != syscall.NewCallback(f) || address != syscall.NewCallbackCDecl(f) {
		panic("one function has two addresses")
	}
	result, _, _ := syscall.SyscallN(address, words...)
	return result
}

func Refusal(f any, _ string) (why string) {
	defer func() { why = fmt.Sprint(recover()) }()
	syscall.NewCallback(f)
	return ""
}

func Run(f func()) {
	enumTimeFormats.Call(callItsArgument, 0, 0, uintptr(unsafe.Pointer(&f)))
}

func ThreadID() uintptr {
	id, _, _ := getCurrentThreadID.Call()
	return id
}

func OnAThread(f func(uintptr) uintptr, n uintptr) uintptr {
	thread, _, err := createThread.Call(0, 64<<10, syscall.NewCallback(f), n, stackSizeIsAReservation, 0)
	if thread == 0 {
		panic(err)
	}
	defer syscall.CloseHandle(syscall.Handle(thread))
	if s, err := syscall.WaitForSingleObject(syscall.Handle(thread), syscall.INFINITE); s != syscall.WAIT_OBJECT_0 {
		panic(err)
	}
	var code uint32
	if done, _, err := getExitCodeThread.Call(thread, uintptr(unsafe.Pointer(&code))); done == 0 {
		panic(err)
	}
	return uintptr(code)
}
