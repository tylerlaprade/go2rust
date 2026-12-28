package main

import (
	"fmt"
	"iter"
	"os"
	"runtime"
	"strconv"
	"sync"
	"sync/atomic"
	"time"
)

func deep(n int) int {
	var pad [64]int
	pad[n%64] = n
	if n == 0 {
		return 0
	}
	return deep(n-1) + pad[(n+1)%64] + 1
}

func endless(n int) int {
	var pad [64]int
	pad[n%64] = n
	return endless(n+1) + pad[(n+1)%64]
}

func wait(n int) (release func()) {
	var started, done sync.WaitGroup
	hold := make(chan struct{})
	for range n {
		started.Add(1)
		done.Go(func() {
			started.Done()
			<-hold
		})
	}
	started.Wait()
	return func() { close(hold); done.Wait() }
}

func report(what string, n int, d time.Duration) {
	fmt.Fprintf(os.Stderr, "%s: %.0f ns each, %.3f s\n", what, float64(d.Nanoseconds())/float64(n), d.Seconds())
}

func start(n int) {
	for i := range 3 {
		at := time.Now()
		release := wait(n)
		report(fmt.Sprintf("start %d round %d", n, i), n, time.Since(at))
		at = time.Now()
		release()
		report(fmt.Sprintf("finish %d round %d", n, i), n, time.Since(at))
	}
}

func switches(n, rings int) {
	release := wait(n)
	const size, turns = 8, 40000
	for round := range 3 {
		var done sync.WaitGroup
		at := time.Now()
		for range rings {
			first := make(chan int)
			in := first
			for range size - 1 {
				out := make(chan int)
				go func(in, out chan int) {
					for v := range in {
						out <- v + 1
					}
					close(out)
				}(in, out)
				in = out
			}
			last := in
			done.Go(func() {
				sum := 0
				go func() {
					for i := range turns {
						first <- i
					}
					close(first)
				}()
				for v := range last {
					sum += v
				}
				if want := turns*(turns-1)/2 + turns*(size-1); sum != want {
					panic(fmt.Sprint(sum, want))
				}
			})
		}
		done.Wait()
		report(fmt.Sprintf("switch among %d, %d rings, round %d", n, rings, round), rings*size*turns, time.Since(at))
	}
	release()
}

func numbers(n int) iter.Seq[int] {
	return func(yield func(int) bool) {
		for i := range n {
			if !yield(deep(i % 50)) {
				return
			}
		}
	}
}

func recovers(n int) (r any) {
	defer func() { r = recover() }()
	if deep(n) == n {
		panic(n)
	}
	return nil
}

func leave(n int) {
	release := wait(n)
	stop := make(chan struct{})
	go func() {
		for {
			select {
			case <-stop:
				return
			default:
				runtime.GC()
			}
		}
	}()
	var sum atomic.Int64
	var done sync.WaitGroup
	for i := range 6000 {
		done.Go(func() {
			kept := make([]*int, 0, 8)
			for j := range 8 {
				v := i*8 + j
				kept = append(kept, &v)
				switch (i + j) % 7 {
				case 0:
					sum.Add(int64(recovers(j * 300).(int)))
				case 1:
					time.Sleep(time.Microsecond)
				case 2:
					next, stop := iter.Pull(numbers(6))
					next()
					v, _ := next()
					sum.Add(int64(v))
					stop()
				case 3:
					runtime.LockOSThread()
					runtime.Gosched()
					runtime.UnlockOSThread()
				case 4:
					c := make(chan int)
					go func() {
						defer func() { c <- deep(j * 1000) }()
						runtime.Goexit()
					}()
					sum.Add(int64(<-c))
				case 5:
					sum.Add(int64(deep(4000)))
				case 6:
					if _, err := os.Stat("/no/such/file"); err == nil {
						panic("it exists")
					}
				}
			}
			for j, p := range kept {
				if *p != i*8+j {
					panic("a value changed")
				}
			}
		})
	}
	done.Wait()
	close(stop)
	release()
	fmt.Println("left", sum.Load())
}

func overflow(n int) {
	wait(n)()
	wait(n)
	for range 3 {
		go func() {
			for {
				runtime.GC()
			}
		}()
	}
	go endless(0)
	select {}
}

func main() {
	n := func(i int) int { v, _ := strconv.Atoi(os.Args[i]); return v }
	switch os.Args[1] {
	case "start":
		start(n(2))
	case "switches":
		switches(n(2), n(3))
	case "leave":
		leave(n(2))
	case "overflow":
		overflow(n(2))
	default:
		panic(os.Args[1])
	}
}
