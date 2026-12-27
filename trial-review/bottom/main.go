package main

import (
	"fmt"
	"os"
	"runtime"
	"strconv"
	"sync/atomic"
)

var reached, collected atomic.Bool

//go:noinline
func deep(n int) int {
	var a [2]int
	a[n&1] = n
	if n == 0 {
		reached.Store(true)
		for !collected.Load() {
		}
		return a[0]
	}
	r := deep(n - 1)
	return r + a[r&1]
}

func main() {
	n, _ := strconv.Atoi(os.Args[1])
	reached.Store(false)
	collected.Store(false)
	done := make(chan int)
	go func() { done <- deep(n) }()
	for !reached.Load() {
		runtime.Gosched()
	}
	for range 50 {
		runtime.GC()
	}
	collected.Store(true)
	<-done
	fmt.Println("fits")
}
