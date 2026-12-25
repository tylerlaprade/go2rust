package main

import (
	"fmt"
	"reflect"
	"runtime"
	"sync"
	"sync/atomic"
	"time"
)

type a struct{ n int }
type b struct{ s string }
type c struct{ p *a }
type d struct{ m map[string]int }

func describe(n int) int {
	total := 0
	for _, v := range []any{a{n}, b{"b"}, c{&a{n}}, d{}, &a{n}, &b{}, []a{{n}}, []b{}, [2]a{}, n, "s", 1.5, []int{n}, map[a]b{}, []*c{}, &d{}} {
		total += len(reflect.TypeOf(v).String())
	}
	return total
}

func main() {
	want := describe(0)
	var stop atomic.Bool
	var wrong atomic.Int64
	var wg sync.WaitGroup
	for range 12 {
		wg.Go(func() {
			for n := 0; !stop.Load(); n++ {
				if describe(n) != want {
					wrong.Add(1)
				}
				if n%5 == 0 {
					time.Sleep(time.Microsecond)
				}
			}
		})
	}
	wg.Go(func() {
		for !stop.Load() {
			runtime.GC()
		}
	})
	for start, n := time.Now(), 0; time.Since(start) < 2*time.Second; n++ {
		runtime.GOMAXPROCS(1 + n%2*15)
		time.Sleep(20 * time.Microsecond)
	}
	stop.Store(true)
	wg.Wait()
	fmt.Println("wrong", wrong.Load())
}
