package main

import (
	"context"
	"errors"
	"fmt"
	"iter"
	"runtime"
	"sync"
	"testing"
	"testing/synctest"
	"time"
)

func run(name string, f func(t *testing.T)) {
	fmt.Println("---", name)
	synctest.Test(&testing.T{}, f)
}

func panics(name string, f func()) {
	defer func() {
		r := recover()
		_, isRuntime := r.(runtime.Error)
		fmt.Printf("%s: %v %T %v\n", name, r, r, isRuntime)
	}()
	f()
}

var shared sync.WaitGroup

func main() {
	run("clock", func(t *testing.T) {
		start := time.Now()
		fmt.Println(start.UTC())
		time.Sleep(36 * time.Hour)
		fmt.Println(time.Since(start), time.Now().UTC())
	})

	run("order", func(t *testing.T) {
		start := time.Now()
		var mu sync.Mutex
		var log []string
		note := func(s string) {
			mu.Lock()
			defer mu.Unlock()
			log = append(log, fmt.Sprint(s, "@", time.Since(start)))
		}
		for i := range 5 {
			go func() {
				time.Sleep(time.Duration(5-i) * time.Second)
				note(fmt.Sprint("g", i))
			}()
		}
		time.AfterFunc(2500*time.Millisecond, func() { note("after") })
		stopped := time.AfterFunc(time.Second/2, func() { note("never") })
		fmt.Println(stopped.Stop())
		synctest.Wait()
		fmt.Println(len(log))
		time.Sleep(3 * time.Second)
		synctest.Wait()
		fmt.Println(len(log))
		time.Sleep(time.Minute)
		fmt.Println(log)
	})

	run("channels", func(t *testing.T) {
		jobs, results := make(chan int), make(chan int, 3)
		var wg sync.WaitGroup
		for range 3 {
			wg.Go(func() {
				for j := range jobs {
					time.Sleep(time.Duration(j) * time.Millisecond)
					results <- j * j
				}
			})
		}
		go func() {
			for i := range 9 {
				jobs <- i
			}
			close(jobs)
			wg.Wait()
			close(results)
		}()
		sum := 0
		for r := range results {
			sum += r
		}
		fmt.Println(sum)
	})

	run("context", func(t *testing.T) {
		const timeout = 5 * time.Second
		ctx, cancel := context.WithTimeout(t.Context(), timeout)
		defer cancel()
		time.Sleep(timeout - time.Nanosecond)
		synctest.Wait()
		fmt.Println(ctx.Err())
		time.Sleep(time.Nanosecond)
		synctest.Wait()
		fmt.Println(ctx.Err(), errors.Is(ctx.Err(), context.DeadlineExceeded))
	})

	run("ticker", func(t *testing.T) {
		tick := time.NewTicker(time.Second)
		done := time.After(3500 * time.Millisecond)
		start := time.Now()
		for n := 0; ; n++ {
			select {
			case at := <-tick.C:
				fmt.Println(n, at.Sub(start))
				continue
			case <-done:
			}
			break
		}
		tick.Reset(time.Minute)
		fmt.Println((<-tick.C).Sub(start))
		tick.Stop()
		now := time.NewTimer(0)
		fmt.Println((<-now.C).Sub(start), now.Reset(time.Hour), now.Stop())
	})

	run("cond", func(t *testing.T) {
		var mu sync.Mutex
		c := sync.NewCond(&mu)
		ready, seen := false, 0
		for range 3 {
			go func() {
				mu.Lock()
				defer mu.Unlock()
				for !ready {
					c.Wait()
				}
				seen++
			}()
		}
		synctest.Wait()
		fmt.Println(seen)
		mu.Lock()
		ready = true
		mu.Unlock()
		c.Broadcast()
		synctest.Wait()
		fmt.Println(seen)
	})

	run("pull", func(t *testing.T) {
		next, stop := iter.Pull(func(yield func(time.Duration) bool) {
			start := time.Now()
			for yield(time.Since(start)) {
				time.Sleep(time.Second)
			}
		})
		for range 3 {
			fmt.Println(next())
		}
		stop()
		fmt.Println(next())
	})

	run("goexit", func(t *testing.T) {
		var wg sync.WaitGroup
		wg.Go(func() {
			time.Sleep(time.Second)
			runtime.Goexit()
		})
		wg.Wait()
		fmt.Println("waited")
	})

	run("cleanup", func(t *testing.T) {
		start := time.Now()
		t.Cleanup(func() { fmt.Println("cleanup after", time.Since(start)) })
		time.Sleep(time.Second)
	})

	run("package variable", func(t *testing.T) {
		shared.Add(1)
		go func() {
			time.Sleep(time.Second)
			shared.Done()
		}()
		time.Sleep(2 * time.Second)
		shared.Wait()
		fmt.Println("done")
	})

	before := time.Now()
	run("long", func(t *testing.T) { time.Sleep(10000 * time.Hour) })
	fmt.Println(time.Since(before) < time.Hour)

	panics("wait outside", synctest.Wait)
	panics("main exits", func() {
		synctest.Test(&testing.T{}, func(*testing.T) { go func() { select {} }() })
	})
	panics("all blocked", func() {
		synctest.Test(&testing.T{}, func(*testing.T) { <-make(chan int) })
	})
	panics("nested", func() {
		synctest.Test(&testing.T{}, func(t *testing.T) {
			defer func() { fmt.Println("inner", recover()) }()
			synctest.Test(t, func(*testing.T) {})
		})
	})
}
