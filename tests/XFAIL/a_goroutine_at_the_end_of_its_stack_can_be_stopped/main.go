package main

import (
	"fmt"
	"os"
	"os/exec"
	"runtime"
	"runtime/debug"
	"strconv"
	"strings"
	"sync/atomic"
	"syscall"
	"time"
	"unsafe"
)

const deeperThanAnyStack = 1 << 26

var left *int64

var reached, collected atomic.Bool

//go:noinline
func deep(n int) int {
	var a [2]int
	a[n&1] = n
	*left = int64(n)
	if n == 0 {
		reached.Store(true)
		for !collected.Load() {
		}
		return a[0]
	}
	r := deep(n - 1)
	return r + a[r&1]
}

func shared(file string) *int64 {
	f, err := os.OpenFile(file, os.O_RDWR, 0)
	if err != nil {
		panic(err)
	}
	defer f.Close()
	b, err := syscall.Mmap(int(f.Fd()), 0, 8, syscall.PROT_READ|syscall.PROT_WRITE, syscall.MAP_SHARED)
	if err != nil {
		panic(err)
	}
	return (*int64)(unsafe.Pointer(&b[0]))
}

func child(levels int) {
	debug.SetMaxStack(1 << 22)
	reached.Store(false)
	collected.Store(false)
	done := make(chan int)
	go func() { done <- deep(levels) }()
	for !reached.Load() {
		runtime.Gosched()
	}
	for range 3 {
		runtime.GC()
	}
	collected.Store(true)
	<-done
	fmt.Println("finished")
}

func run(file string, levels int) string {
	cmd := exec.Command(os.Args[0], file, strconv.Itoa(levels))
	late := time.AfterFunc(20*time.Second, func() { cmd.Process.Kill() })
	defer late.Stop()
	out, err := cmd.CombinedOutput()
	switch said := string(out); {
	case err == nil && said == "finished\n":
		return "finished"
	case err != nil && err.Error() == "exit status 2" && strings.Contains(said, "fatal error: stack overflow"):
		return "overflowed"
	default:
		first, _, _ := strings.Cut(said, "\n")
		return fmt.Sprintf("%v, printed %q", err, first)
	}
}

func main() {
	if len(os.Args) == 3 {
		levels, _ := strconv.Atoi(os.Args[2])
		left = shared(os.Args[1])
		child(levels)
		return
	}
	f, err := os.CreateTemp("", "left")
	if err != nil {
		panic(err)
	}
	defer os.Remove(f.Name())
	if err := f.Truncate(8); err != nil {
		panic(err)
	}
	left = shared(f.Name())
	fmt.Println("without end:", run(f.Name(), deeperThanAnyStack))
	deepest := deeperThanAnyStack - int(*left)
	for levels := deepest - 3; levels <= deepest+2; levels++ {
		if said := run(f.Name(), levels); said != "finished" && said != "overflowed" {
			fmt.Println(levels-deepest, "from the deepest:", said)
		}
	}
	fmt.Println("every goroutine finished or overflowed")
}
