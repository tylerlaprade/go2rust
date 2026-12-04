// A deferred call and a go statement's call evaluate their receiver at the
// statement, as Go's spec says: an interface held in a field or an element,
// and a pointer read from a slice with an index, are the ones the statement
// saw, not the ones there when the call runs.
package main

import (
	"fmt"
	"sync"
)

type Closer interface{ Close() string }

type file struct{ name string }

func (f file) Close() string {
	fmt.Println("close", f.name)
	return f.name
}

type pfile struct{ name string }

func (f *pfile) Close() string {
	fmt.Println("pclose", f.name)
	return f.name
}

type holder struct {
	c  Closer
	cs []Closer
}

func main() {
	h := &holder{c: file{"a"}, cs: []Closer{file{"b"}, &pfile{"c"}}}
	defer h.c.Close()
	defer h.cs[0].Close()
	f := h.cs[1].Close
	h.c = file{"z"}
	h.cs[0] = file{"y"}
	h.cs[1] = file{"x"}
	f()
	p := &pfile{"p"}
	defer p.Close()
	g := p.Close
	p.name = "q"
	g()
	i := 0
	arr := []*pfile{{"i0"}, {"i1"}}
	defer arr[i].Close()
	i = 1

	var wg sync.WaitGroup
	start := make(chan bool)
	wg.Add(1)
	run := func(c Closer) {
		defer wg.Done()
		<-start
		c.Close()
	}
	go run(h.cs[0])
	h.cs[0] = file{"w"}
	close(start)
	wg.Wait()
	done := make(chan bool)
	ws := []Waiter{{done}}
	j := 0
	go ws[j].Wait("go element")
	ws[0] = Waiter{}
	<-done
}

type Waiter struct{ done chan bool }

func (w Waiter) Wait(tag string) {
	fmt.Println(tag, w.done != nil)
	w.done <- true
}
