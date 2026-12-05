package main

import (
	"fmt"
	"sync"
)

// defer and go evaluate the function value of their call at the
// statement, as they do its arguments: defer trace("f")() calls trace at
// once, and defer fns[0]() calls the func fns[0] holds then.

func trace(name string) func() {
	fmt.Println("enter", name)
	return func() { fmt.Println("exit", name) }
}

type T struct {
	n       int
	handler func(string)
}

func (t *T) begin(tag string) func(int) {
	fmt.Println("begin", tag, t.n)
	return func(code int) { fmt.Println("end", tag, code, t.n) }
}

func work() {
	defer trace("work")()
	fmt.Println("working")
}

func work2() {
	t := &T{n: 1, handler: func(s string) { fmt.Println("handler 1", s) }}
	defer t.begin("x")(42)
	defer t.handler("deferred")
	t.n = 2
	t.handler = func(s string) { fmt.Println("handler 2", s) }
	fns := []func(){func() { fmt.Println("slice fn") }}
	defer fns[0]()
	fns[0] = func() { fmt.Println("replaced") }
	m := map[string]func(){"k": func() { fmt.Println("map fn") }}
	defer m["k"]()
	m["k"] = func() { fmt.Println("map replaced") }
	fmt.Println("work2 body")
}

func main() {
	work()
	work2()
	var wg sync.WaitGroup
	wg.Add(1)
	start := func(name string) func() {
		fmt.Println("start", name)
		return func() {
			defer wg.Done()
			fmt.Println("running", name)
		}
	}
	go start("g")()
	wg.Wait()
	func() {
		defer trace("lit")()
		fmt.Println("in lit")
	}()
}
