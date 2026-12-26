package main

import (
	"fmt"
	"os"
	"os/exec"
	"runtime"
	"syscall"
	"time"
)

var (
	kernel     = syscall.NewLazyDLL("kernel32.dll")
	getProcess = kernel.NewProc("GetCurrentProcess")
	setMask    = kernel.NewProc("SetProcessAffinityMask")
)

func limitTo(mask uintptr) {
	process, _, _ := getProcess.Call()
	if ok, _, err := setMask.Call(process, mask); ok == 0 {
		panic(err)
	}
}

func settles(want int) bool {
	for range 450 {
		if runtime.GOMAXPROCS(0) == want {
			return true
		}
		time.Sleep(100 * time.Millisecond)
	}
	return false
}

func child(name string, mask uintptr, env ...string) {
	limitTo(mask)
	cmd := exec.Command(os.Args[0], name)
	cmd.Env = append(os.Environ(), env...)
	cmd.Stdout, cmd.Stderr = os.Stdout, os.Stderr
	fmt.Println(name, mask, env)
	if err := cmd.Run(); err != nil {
		fmt.Println(err)
	}
}

func main() {
	if len(os.Args) > 1 {
		fmt.Println("  at the start", runtime.NumCPU(), runtime.GOMAXPROCS(0))
		switch os.Args[1] {
		case "narrows":
			limitTo(1)
			fmt.Println("  after narrowing", settles(1), runtime.NumCPU(), runtime.GOMAXPROCS(0))
			limitTo(3)
			fmt.Println("  after widening", settles(2), runtime.NumCPU(), runtime.GOMAXPROCS(0))
		case "sets":
			runtime.GOMAXPROCS(3)
			limitTo(1)
			time.Sleep(3 * time.Second)
			fmt.Println("  its own number stays", runtime.NumCPU(), runtime.GOMAXPROCS(0))
			runtime.SetDefaultGOMAXPROCS()
			fmt.Println("  back to the default", runtime.NumCPU(), runtime.GOMAXPROCS(0))
		}
		return
	}
	all := uintptr(1)<<runtime.NumCPU() - 1
	fmt.Println(runtime.NumCPU() == runtime.GOMAXPROCS(0), runtime.NumCPU())
	child("starts", 1)
	child("starts", 2)
	child("starts", 3)
	child("starts", 1, "GOMAXPROCS=3")
	child("narrows", all)
	child("narrows", all, "GODEBUG=updatemaxprocs=0")
	child("sets", all)
}
