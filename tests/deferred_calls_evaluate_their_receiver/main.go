// A deferred call evaluates its receiver at the defer statement, as Go's
// spec says: an interface held in a field or an element, and a pointer read
// from a slice with an index, are the ones the statement saw, not the ones
// there when the deferred call runs.
package main

import "fmt"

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
}
