package main

import (
	"fmt"
	"os"
	"runtime"
	"sync"
	"sync/atomic"
	"time"
)

const rounds, slow = 400, 5 * time.Second

func meet(way string, round, together int, start func(run func(int))) {
	var arrived atomic.Int32
	done := make(chan struct{}, together)
	start(func(i int) {
		arrived.Add(1)
		var waited time.Duration
		last := time.Now()
		for n := 1; int(arrived.Load()) < together; n++ {
			if n%(1<<16) != 0 {
				continue
			}
			now := time.Now()
			waited += min(now.Sub(last), 10*time.Millisecond)
			last = now
			if waited > slow {
				fmt.Printf("stuck: %s, round %d, %d of %d arrived\n", way, round, arrived.Load(), together)
				os.Exit(1)
			}
		}
		done <- struct{}{}
	})
	for range together {
		<-done
	}
}

func main() {
	procs := max(4, min(runtime.NumCPU(), 8))
	runtime.GOMAXPROCS(procs)
	for round := range rounds {
		together := 2 + round%(procs-1)
		meet("go", round, together, func(run func(int)) {
			for i := range together {
				go run(i)
			}
		})
		meet("go from a goroutine", round, together, func(run func(int)) {
			go func() {
				for i := 1; i < together; i++ {
					go run(i)
				}
				run(0)
			}()
		})
		meet("chain", round, together, func(run func(int)) {
			var next func(i int)
			next = func(i int) {
				if i+1 < together {
					go next(i + 1)
				}
				run(i)
			}
			go next(0)
		})
		meet("channel", round, together, func(run func(int)) {
			c := make(chan int)
			for range together {
				go func() { run(<-c) }()
			}
			for i := range together {
				c <- i
			}
		})
		meet("closed channel", round, together, func(run func(int)) {
			c := make(chan int)
			for i := range together {
				go func() { <-c; run(i) }()
			}
			runtime.Gosched()
			close(c)
		})
		meet("wait group", round, together, func(run func(int)) {
			var ready, all sync.WaitGroup
			all.Add(1)
			for i := range together {
				ready.Add(1)
				go func() { ready.Done(); all.Wait(); run(i) }()
			}
			ready.Wait()
			all.Done()
		})
		meet("mutex", round, together, func(run func(int)) {
			var m sync.Mutex
			m.Lock()
			for i := range together {
				go func() { m.Lock(); m.Unlock(); run(i) }()
			}
			runtime.Gosched()
			m.Unlock()
		})
		meet("timer", round, together, func(run func(int)) {
			for i := range together {
				time.AfterFunc(time.Duration(i%2)*50*time.Microsecond, func() { go run(i) })
			}
		})
		r, w, err := os.Pipe()
		if err != nil {
			panic(err)
		}
		wrote := make(chan struct{})
		go func() { w.Write(make([]byte, 1<<20)); w.Close(); close(wrote) }()
		blocked := max(2, min(together, procs-1))
		meet("beside a blocked write", round, blocked, func(run func(int)) {
			for i := range blocked {
				go run(i)
			}
		})
		buffer := make([]byte, 1<<16)
		for {
			if _, err := r.Read(buffer); err != nil {
				break
			}
		}
		<-wrote
		r.Close()
	}
	fmt.Println("all met", rounds)
}
