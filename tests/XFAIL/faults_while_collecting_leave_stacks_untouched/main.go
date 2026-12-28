package main

import (
	"fmt"
	"os"
	"runtime"
	"sync"
	"sync/atomic"
	"syscall"
	"unsafe"
)

const (
	collections = 100
	most        = 1 << 30
)

//go:noinline
func read(at uintptr) int { return *(*int)(unsafe.Pointer(at)) }

func fault() (recovered bool) {
	defer func() { recovered = recover() != nil }()
	return read(64) == 1
}

func mostMemoryUsed() int64 {
	var usage syscall.Rusage
	if err := syscall.Getrusage(syscall.RUSAGE_SELF, &usage); err != nil {
		panic(err)
	}
	if runtime.GOOS == "linux" {
		return int64(usage.Maxrss) << 10
	}
	return int64(usage.Maxrss)
}

func main() {
	var stop atomic.Bool
	var missed atomic.Int64
	var faulting sync.WaitGroup
	for range 3 {
		faulting.Go(func() {
			for !stop.Load() {
				if !fault() {
					missed.Add(1)
				}
			}
		})
	}
	for range collections {
		runtime.GC()
		if mostMemoryUsed() > most {
			fmt.Println("used more than 1 GB")
			os.Exit(1)
		}
	}
	stop.Store(true)
	faulting.Wait()
	fmt.Println("faults not recovered:", missed.Load())
}
