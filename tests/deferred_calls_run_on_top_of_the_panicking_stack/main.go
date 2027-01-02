package main

import (
	"errors"
	"fmt"
	"runtime"
	"strings"
	"sync"
	"time"
)

func stack(name string) {
	pcs := make([]uintptr, 64)
	frames := runtime.CallersFrames(pcs[:runtime.Callers(2, pcs)])
	fmt.Print(name, ":")
	for {
		f, more := frames.Next()
		switch {
		case strings.HasPrefix(f.Function, "main."):
			fmt.Print(" ", f.Function, ":", f.Line)
		case f.Function != "runtime.main" && f.Function != "runtime.goexit":
			fmt.Print(" ", f.Function)
		}
		if !more {
			break
		}
	}
	fmt.Println()
}

func inGoroutine(f func()) {
	done := make(chan bool)
	go func() {
		defer close(done)
		f()
		fmt.Println("the goroutine's function returned")
	}()
	<-done
}

func fail(v any) {
	defer stack("fail's deferred call")
	panic(v)
}

func recoversThenPanics() (n int) {
	defer func() { fmt.Println("outer recovers", recover()); n *= 2; stack("outer") }()
	defer func() {
		fmt.Println("inner recovers", recover())
		n = 21
		fail("second")
	}()
	fail("first")
	return 1
}

func recoversThenExits() {
	defer func() { fmt.Println("after Goexit", recover()); stack("after Goexit") }()
	defer func() {
		fmt.Println("recovers", recover())
		runtime.Goexit()
	}()
	fail("before Goexit")
}

func exitsThenRecovers() {
	defer stack("first deferred")
	func() {
		defer func() { fmt.Println("in between", recover()) }()
		defer func() { fail("during Goexit") }()
		runtime.Goexit()
	}()
	fmt.Println("not reached")
}

func deep(n int) {
	defer func() {
		if n > 0 {
			deep(n - 1)
		}
	}()
	panic(n)
}

func recoversDeep(n int) {
	defer func() { fmt.Println("deep", recover()) }()
	deep(n)
}

func blocks() {
	defer func() { fmt.Println("blocked and recovered", recover()) }()
	defer func() {
		var wg sync.WaitGroup
		for range 8 {
			wg.Add(1)
			go func() { defer wg.Done(); time.Sleep(time.Millisecond) }()
		}
		time.Sleep(2 * time.Millisecond)
		wg.Wait()
		runtime.Gosched()
		stack("blocked")
	}()
	fail("blocks")
}

func grow(n int) int {
	var pad [64]int
	pad[n%64] = n
	if n == 0 {
		return 0
	}
	return grow(n-1) + pad[n%64] - n + 1
}

func grows() {
	defer func() { fmt.Println("grew and recovered", recover()) }()
	defer func() { fmt.Println("grew", grow(10000)) }()
	fail("grows")
}

func recoverHelper() any { return recover() }

func tooDeep() {
	defer func() { fmt.Println("direct", recover()) }()
	defer func() { fmt.Println("helper", recoverHelper()) }()
	defer func() { func() { fmt.Println("literal", recover()) }() }()
	fail("too deep")
}

func result() (n int, err error) {
	defer func() {
		if r := recover(); r != nil {
			n, err = n+1, fmt.Errorf("wrapped: %v", r)
		}
	}()
	defer func() { n = 41 }()
	fail(errors.New("result"))
	return 7, nil
}

type node struct {
	next  *node
	value [16]int
}

func collects() {
	list := &node{}
	for i := range 1000 {
		list = &node{next: list}
		list.value[0] = i
	}
	defer func() {
		recover()
		n := 0
		for p := list; p != nil; p = p.next {
			n += p.value[0]
		}
		fmt.Println("kept", n)
	}()
	defer func() {
		for range 5 {
			runtime.GC()
			garbage := make([]*node, 1000)
			for i := range garbage {
				garbage[i] = &node{}
				garbage[i].value[0] = -1
			}
		}
	}()
	held(&node{next: list}, func() { runtime.GC() })
}

func held(n *node, f func()) {
	defer f()
	p := &node{next: n}
	p.value[3] = 5
	defer func(q **node) {
		runtime.GC()
		fmt.Println("held", (*q).value[3], (*q).next == n)
	}(&p)
	panic("held")
}

func each(yield func(int) bool) {
	defer fmt.Println("each is done")
	for i := range 3 {
		if !yield(i) {
			return
		}
	}
}

func rangeDefers() {
	defer func() { fmt.Println("range recovered", recover()) }()
	defer fmt.Println("the function's own")
	for i := range each {
		defer fmt.Println("from the range", i)
		for j := range each {
			defer fmt.Println("from the inner range", i, j)
			if i == 1 && j == 1 {
				fail("in the range")
			}
		}
	}
}

func rangeRecovers() (s string) {
	for i := range each {
		defer func() { s += fmt.Sprint(i, " ", recover(), "; ") }()
		if i == 1 {
			fail("ranges")
		}
	}
	return "returned"
}

func onces() {
	var once sync.Once
	func() {
		defer func() { fmt.Println("once", recover()) }()
		defer once.Do(func() { fmt.Println("never") })
		once.Do(func() { panic("in once") })
	}()
	calls := 0
	value := sync.OnceValue(func() int { calls++; panic("in value") })
	for range 2 {
		func() {
			defer func() { fmt.Println("value", recover(), calls) }()
			value()
			fmt.Println("not reached")
		}()
	}
	f := sync.OnceFunc(func() { runtime.Goexit() })
	inGoroutine(func() {
		defer func() { fmt.Println("once and Goexit", recover()) }()
		f()
	})
}

func iterates() {
	defer func() { fmt.Println("iterates", recover()) }()
	m := map[string]int{"a": 1}
	for k := range m {
		defer func() { m[k]++; m["b"] = 2; fmt.Println(len(m), m[k]) }()
		var p *node
		fmt.Println(p.value[1])
	}
}

func waits() {
	var wg sync.WaitGroup
	wg.Go(func() { defer fmt.Println("wg deferred"); runtime.Goexit() })
	wg.Wait()
}

func mutexes() {
	var mu sync.Mutex
	func() {
		defer func() { recover() }()
		mu.Lock()
		defer mu.Unlock()
		fail("locked")
	}()
	fmt.Println("free", mu.TryLock())
}

func loops() {
	total := 0
	for i := range 100000 {
		func() {
			defer func() { total += recover().(int) & 1 }()
			panic(i)
		}()
	}
	fmt.Println("loops", total)
}

func exitsTwice() {
	defer stack("exits twice, last")
	defer func() {
		defer stack("exits twice, inner")
		runtime.Goexit()
	}()
	runtime.Goexit()
}

func main() {
	fmt.Println(recoversThenPanics())
	inGoroutine(recoversThenExits)
	inGoroutine(exitsThenRecovers)
	inGoroutine(exitsTwice)
	recoversDeep(5000)
	blocks()
	grows()
	tooDeep()
	fmt.Println(result())
	collects()
	rangeDefers()
	fmt.Println(rangeRecovers())
	onces()
	iterates()
	waits()
	mutexes()
	loops()
}
