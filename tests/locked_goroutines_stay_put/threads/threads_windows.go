package threads

import "syscall"

var currentThread = syscall.NewLazyDLL("kernel32.dll").NewProc("GetCurrentThreadId")

func ID() uintptr {
	id, _, _ := currentThread.Call()
	return id
}

func IsMain() bool { return true }

func SetName(string) {}

func Name() string { return "" }
