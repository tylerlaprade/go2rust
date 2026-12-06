// In a program with goroutines: an element of a slice or an array of funcs
// is assigned a func value of its own: a function, a closure, a method value
// or another element, as fs[i] = f; nil clears it, and a later assignment
// to f does not reach it.
package main

import (
	"fmt"
	"sync"
)

type Handler func(string) string

type T struct{ n int }

func (t T) Show(s string) string { return fmt.Sprint(s, t.n) }

type Router struct {
	routes []Handler
}

var makers = make([]func() string, 3)

func register(i int, f func() string) { makers[i] = f }

func upper(s string) string {
	b := []byte(s)
	for i := range b {
		if 'a' <= b[i] && b[i] <= 'z' {
			b[i] -= 'a' - 'A'
		}
	}
	return string(b)
}

func lower(s string) string {
	b := []byte(s)
	for i := range b {
		if 'A' <= b[i] && b[i] <= 'Z' {
			b[i] += 'a' - 'A'
		}
	}
	return string(b)
}

func mk(p string) func(string) string {
	return func(s string) string { return p + s }
}

func main() {
	fs := make([]func(string) string, 6)
	up := upper
	fs[0] = up
	fs[1] = func(s string) string { return s + "!" }
	fs[2] = mk("pre-")
	fs[3] = T{7}.Show
	fs[4] = fs[1]
	fs[1] = nil
	g := fs[2]
	fs[5] = g
	g = up
	for i, f := range fs {
		if f == nil {
			fmt.Println(i, "nil")
			continue
		}
		fmt.Println(i, f("x"))
	}
	fmt.Println(g("z"))

	var arr [3]func() int
	k := 5
	arr[0] = func() int { return k }
	k = 6
	arr[2] = arr[0]
	fmt.Println(arr[0](), arr[1] == nil, arr[2]())

	r := &Router{routes: make([]Handler, 2)}
	r.routes[0] = func(s string) string { return "h:" + s }
	var h Handler = lower
	r.routes[1] = h
	h = nil
	fmt.Println(r.routes[0]("A"), r.routes[1]("B"), h == nil)

	register(0, func() string { return "a" })
	register(2, func() string { return "c" })
	for i, m := range makers {
		if m != nil {
			fmt.Println("maker", i, m())
		}
	}

	// A goroutine fills its own element.
	var wg sync.WaitGroup
	jobs := make([]func() int, 4)
	for i := range jobs {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			jobs[i] = func() int { return i * i }
		}(i)
	}
	wg.Wait()
	for _, job := range jobs {
		fmt.Print(job(), " ")
	}
	fmt.Println()
}
