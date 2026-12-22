package main

import (
	"fmt"
	"runtime"
	"sync"
	"time"
	"weak"
)

type node struct {
	next  *node
	value int
}

func compare() {
	var zero weak.Pointer[node]
	fmt.Println("zero:", zero.Value() == nil, zero == weak.Make[node](nil))

	a, b := &node{value: 1}, &node{value: 2}
	wa, wb := weak.Make(a), weak.Make(b)
	fmt.Println("same object:", wa == weak.Make(a), wa == weak.Make(wa.Value()))
	fmt.Println("other object:", wa == wb)
	field := weak.Make(&a.value)
	fmt.Println("field:", field == weak.Make(&a.value), field == weak.Make(&b.value), *field.Value())

	byObject := map[weak.Pointer[node]]string{wa: "a", wb: "b"}
	runtime.GC()
	fmt.Println("after a collection:", wa.Value() == a, wa == weak.Make(a), byObject[weak.Make(a)], byObject[weak.Make(b)])
	*field.Value() = 5
	fmt.Println("through the field:", a.value)
	runtime.KeepAlive(a)
	runtime.KeepAlive(b)
}

func drop(n int) []weak.Pointer[node] {
	dropped := make([]weak.Pointer[node], n)
	for i := range dropped {
		dropped[i] = weak.Make(&node{value: i})
	}
	return dropped
}

func collected() {
	dropped := drop(200)
	gone := 0
	for deadline := time.Now().Add(10 * time.Second); gone < 150 && time.Now().Before(deadline); {
		runtime.GC()
		gone = 0
		for _, w := range dropped {
			if w.Value() == nil {
				gone++
			}
		}
	}
	fmt.Println("most were collected:", gone >= 150)

	distinct := map[weak.Pointer[node]]bool{}
	for _, w := range dropped {
		distinct[w] = true
	}
	for _, w := range drop(200) {
		distinct[w] = true
	}
	fmt.Println("a new object never equals a collected one:", len(distinct) == 400)
}

func beforeFinalizer() {
	nilFirst := make(chan bool, 100)
	func() {
		for i := range 100 {
			n := &node{value: i}
			w := weak.Make(n)
			runtime.SetFinalizer(n, func(*node) { nilFirst <- w.Value() == nil })
		}
	}()
	all, seen := true, 0
	deadline := time.Now().Add(10 * time.Second)
	for seen < 50 && time.Now().Before(deadline) {
		runtime.GC()
		select {
		case ok := <-nilFirst:
			all = all && ok
			seen++
		case <-time.After(20 * time.Millisecond):
		}
	}
	fmt.Println("nil before the finalizer ran:", seen >= 50, all)
}

func strongWhileCollecting() {
	stop := time.Now().Add(500 * time.Millisecond)
	var wg sync.WaitGroup
	wg.Add(1)
	go func() {
		defer wg.Done()
		for time.Now().Before(stop) {
			runtime.GC()
		}
	}()
	broken := make(chan int, 4)
	for id := range 4 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			bad := 0
			for i := 0; time.Now().Before(stop); i++ {
				w := weak.Make(&node{value: i})
				if n := w.Value(); n != nil {
					n.next = &node{value: id}
					runtime.Gosched()
					if n.value != i || n.next.value != id {
						bad++
					}
				}
			}
			broken <- bad
		}()
	}
	wg.Wait()
	bad := 0
	for range 4 {
		bad += <-broken
	}
	fmt.Println("objects broken while collecting:", bad)
}

func main() {
	compare()
	collected()
	beforeFinalizer()
	strongWhileCollecting()
}
