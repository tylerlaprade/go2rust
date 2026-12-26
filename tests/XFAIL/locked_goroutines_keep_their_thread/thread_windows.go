package main

import "syscall"

var currentThread = syscall.NewLazyDLL("kernel32.dll").NewProc("GetCurrentThreadId")

func thread() uintptr {
	id, _, _ := currentThread.Call()
	return id
}

func isTheMainThread() bool { return true }

func nameThread(string) {}

func threadName() string { return "" }
