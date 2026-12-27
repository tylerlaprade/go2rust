package main

import (
	"fmt"
	"os"
	"runtime"
	"sync"
	"sync/atomic"
	"time"
)

func below(n int, f func()) int {
	var pad [32]int
	pad[n%32] = n
	if n == 0 {
		f()
		return pad[0]
	}
	return below(n-1, f) + pad[(n+1)%32]
}

func recovers(n int) (r any) {
	defer func() { r = recover() }()
	below(n, func() { runtime.Gosched(); panic(n) })
	return nil
}

func endless(n int) int {
	var pad [64]int
	pad[n%64] = n
	return endless(n+1) + pad[(n+1)%64]
}

var sink atomic.Int64

func busy(d time.Duration) {
	for start := time.Now(); time.Since(start) < d; {
		n := 0
		for i := range 1 << 16 {
			n += i ^ n
		}
		sink.Add(int64(n & 1))
	}
}

func main() {
	var waiting sync.WaitGroup
	for range 20000 {
		waiting.Add(1)
		go func() { waiting.Done(); select {} }()
	}
	waiting.Wait()
	var blocked, landed, exited, ran atomic.Int64
	for round := range 5 {
		var done sync.WaitGroup
		there, back := make(chan int), make(chan int)
		for i := range 400 {
			done.Go(func() {
				for range 50 {
					there <- i
					<-back
				}
				blocked.Add(1)
			})
			done.Go(func() {
				for range 50 {
					<-there
					back <- i
				}
			})
			done.Go(func() {
				for n := range 20 {
					if recovers(n*20) == n*20 {
						landed.Add(1)
					}
				}
			})
			done.Go(func() {
				defer exited.Add(1)
				below(i, func() { runtime.Gosched(); runtime.Goexit() })
			})
			done.Go(func() {
				below(i, func() { time.Sleep(time.Millisecond) })
				ran.Add(1)
			})
		}
		for range 2 * runtime.GOMAXPROCS(0) {
			done.Go(func() { busy(30 * time.Millisecond) })
		}
		done.Go(func() {
			runtime.LockOSThread()
			below(100, func() { runtime.Gosched(); time.Sleep(time.Millisecond) })
			runtime.UnlockOSThread()
		})
		done.Wait()
		if round%2 == 0 {
			runtime.GC()
		}
	}
	fmt.Println(blocked.Load(), landed.Load(), exited.Load(), ran.Load())
	if len(os.Args) > 1 {
		go endless(0)
		select {}
	}
}
