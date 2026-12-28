package main

import (
	"fmt"
	"runtime"
	"sync"
	"time"
	"unsafe"

	"go2rust/tests/XFAIL/windows_calls_back_into_go/system"
)

type pair struct {
	a, b int16
}

type small struct {
	n [1]uint8
}

type point struct{ x, y int }

var swapped = &point{1, 2}

func add(a, b uintptr) uintptr { return a + b }

func goroutines() {
	system.Run(func() { fmt.Println("goroutines:", runtime.NumGoroutine()) })
	fmt.Println("with another thread's:", system.OnAThread(func(uintptr) uintptr { return uintptr(runtime.NumGoroutine()) }, 0))
}

func arguments() {
	fmt.Println("two words:", system.Call(add, 3, 4))
	fmt.Println("no words:", system.Call(func() uintptr { return 42 }))
	fmt.Println("narrow:", system.Call(func(a uint8, b int16, c int32, d bool, e small, f pair) uintptr {
		fmt.Println(a, b, c, d, e, f)
		return uintptr(a) + uintptr(f.b)
	}, 0x1ff, 0xffff, 0xfffffffe, 1, 0xaa07, 5<<16|0xfffe))
	fmt.Println("twenty:", system.Call(func(a, b, c, d, e, f, g, h, i, j uintptr, k uint8, l uint16, m uint8, n, o, p, q, r, s, t uintptr) uintptr {
		fmt.Println(a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p, q, r, s, t)
		return a + b*2 + t*3
	}, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 0x10b, 12, 0x10d, 14, 15, 16, 17, 18, 19, 20))
	fmt.Println("empty between:", system.Call(func(a uintptr, _ struct{}, b uintptr) uintptr { return a*10 + b }, 6, 7))
	fmt.Println("pointer:", system.Call(func(p *point) *point { p.x, p.y = p.y, p.x; return p }, uintptr(unsafe.Pointer(swapped))) == uintptr(unsafe.Pointer(swapped)), *swapped)
	fmt.Println("negative:", int(system.Call(func(n int) int { return -n }, 9)))
	fmt.Println("first of two halves:", uint32(system.Call(func() struct{ a, b int32 } { return struct{ a, b int32 }{1, 2} })))
	fmt.Println("half after a float:", uint32(system.Call(func() struct {
		f float32
		n int32
	} {
		return struct {
			f float32
			n int32
		}{1.5, 7}
	})))
	fmt.Println("half in an array:", uint32(system.Call(func() struct {
		_ struct{}
		n [1]int32
		m int32
	} {
		return struct {
			_ struct{}
			n [1]int32
			m int32
		}{n: [1]int32{3}, m: 4}
	})))
	fmt.Println("no function:", recovered(func() { system.Call((func() uintptr)(nil)) }))
	captured := 0
	count := func(n uintptr) uintptr { captured += int(n); return uintptr(captured) }
	for range 100 {
		system.Call(count, 2)
	}
	fmt.Println("captured:", captured)
}

func refusals() {
	const expected = "compileCallback: expected function with one uintptr-sized result"
	const unsupported = " is currently not supported for use in system callbacks"
	for _, c := range []struct {
		function any
		want     string
	}{
		{nil, expected},
		{7, expected},
		{func() {}, expected},
		{func() (uintptr, uintptr) { return 0, 0 }, expected},
		{func() uint32 { return 0 }, expected},
		{func() float64 { return 0 }, "compileCallback: float results not supported"},
		{func(string) uintptr { return 0 }, "compileCallback: argument size is larger than uintptr"},
		{func(float32) uintptr { return 0 }, "compileCallback: float arguments not supported"},
		{func(map[string]int) uintptr { return 0 }, "compileCallback: type map[string]int" + unsupported},
		{func(chan point) uintptr { return 0 }, "compileCallback: type chan main.point" + unsupported},
		{func([2]uint8) uintptr { return 0 }, "compileCallback: type [2]uint8" + unsupported},
		{func(struct{ f float32 }) uintptr { return 0 }, "compileCallback: type float32" + unsupported},
	} {
		if got := system.Refusal(c.function, c.want); got != c.want {
			fmt.Printf("%T: %q, not %q\n", c.function, got, c.want)
		}
	}
	fmt.Println("refused")
}

func recovered(f func()) (value any) {
	defer func() { value = recover() }()
	system.Run(f)
	return "returned"
}

func panics() {
	fmt.Println(recovered(func() { panic("from a callback") }))
	fmt.Println(recovered(func() { var p *point; p.x++ }))
	fmt.Println(recovered(func() {
		fmt.Println("inner:", recovered(func() { panic("nested") }))
		panic("outer")
	}))
	n := 0
	for range 10000 {
		if recovered(func() { panic("again") }) == "again" {
			n++
		}
	}
	fmt.Println(n, "recovered")
	system.Run(func() {
		defer func() { fmt.Println("recovered inside:", recover()) }()
		var m map[string]int
		m["a"] = 1
	})
	done := make(chan string)
	go func() {
		defer close(done)
		defer func() { done <- fmt.Sprint("deferred, ", recover()) }()
		system.Run(runtime.Goexit)
		done <- "not reached"
	}()
	for s := range done {
		fmt.Println(s)
	}
}

func blocks() {
	c := make(chan int)
	go func() {
		for range 1000 {
			c <- <-c + 1
		}
	}()
	sum := 0
	system.Run(func() {
		thread := system.ThreadID()
		for i := range 1000 {
			c <- i
			sum += <-c
			if i%100 == 0 {
				runtime.GC()
				time.Sleep(time.Millisecond)
			}
			if system.ThreadID() != thread {
				panic("a callback changed threads")
			}
		}
	})
	fmt.Println("sum:", sum)

	var wait sync.WaitGroup
	var mu sync.Mutex
	total := 0
	for i := range 32 {
		wait.Go(func() {
			for range 20 {
				system.Run(func() {
					runtime.Gosched()
					mu.Lock()
					defer mu.Unlock()
					total += i
				})
			}
		})
	}
	wait.Wait()
	fmt.Println("total:", total)
}

func depth(n int) int {
	var room [64]int
	room[n%64] = n
	if n == 0 {
		return 0
	}
	return depth(n-1) + room[n%64] - n + 1
}

func threads() {
	fmt.Println("result:", system.OnAThread(func(n uintptr) uintptr { return n + 1 }, 122))
	fmt.Println("deep:", system.OnAThread(func(n uintptr) uintptr { return uintptr(depth(int(n))) }, 100000))
	fmt.Println("recovered:", system.OnAThread(func(n uintptr) uintptr {
		defer func() { fmt.Println(recover()) }()
		var p *point
		return uintptr(p.y)
	}, 1))
	fmt.Println("nested:", system.OnAThread(func(n uintptr) uintptr {
		system.Run(func() { n *= 2 })
		fmt.Println(recovered(func() { panic("on another thread") }))
		return n
	}, 21))
	results := make(chan uintptr)
	kept := make([][]*point, 16)
	var wait sync.WaitGroup
	for i := range kept {
		wait.Go(func() {
			system.OnAThread(func(n uintptr) uintptr {
				for j := range 20000 {
					p := &point{int(n), j}
					if j%100 == 0 {
						kept[n] = append(kept[n], p)
					}
				}
				results <- n
				return 0
			}, uintptr(i))
		})
	}
	sum := uintptr(0)
	for range kept {
		sum += <-results
	}
	wait.Wait()
	runtime.GC()
	for i, points := range kept {
		for j, p := range points {
			if *p != (point{i, j * 100}) {
				fmt.Println("lost", i, j, *p)
			}
		}
	}
	fmt.Println("sum:", sum)
}

func main() {
	goroutines()
	arguments()
	refusals()
	panics()
	blocks()
	threads()
}
