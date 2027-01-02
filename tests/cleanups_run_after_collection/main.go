// runtime.AddCleanup (Go 1.24) runs cleanup(arg) once the object its
// pointer points into is unreachable, unless Stop cancelled it.
package main

import (
	"fmt"
	"runtime"
)

type resource struct {
	id  int
	buf [128]byte
}

var cleaned = make(chan int, 100)

var global resource

func open(n int) []runtime.Cleanup {
	var cs []runtime.Cleanup
	for i := 0; i < n; i++ {
		r := &resource{id: i}
		// A pointer into the object, not to its start.
		p := &r.buf[i%128]
		cs = append(cs, runtime.AddCleanup(p, func(id int) { cleaned <- id }, i))
	}
	return cs
}

func main() {
	cs := open(100)
	for i := 0; i < len(cs); i += 2 {
		cs[i].Stop()
	}
	runtime.GC()
	id := <-cleaned
	fmt.Println("a cleanup ran:", id >= 0 && id < 100, "not a stopped one:", id%2 == 1)

	// A global is never collected: its cleanup never runs.
	runtime.AddCleanup(&global, func(int) { fmt.Println("never") }, 0).Stop()
	var none runtime.Cleanup
	none.Stop()

	func() {
		defer func() { fmt.Println(recover()) }()
		r := new(resource)
		runtime.AddCleanup(r, func(*resource) {}, r)
	}()
	func() {
		defer func() { fmt.Println(recover()) }()
		var r *resource
		runtime.AddCleanup(r, func(int) {}, 0)
	}()
}
