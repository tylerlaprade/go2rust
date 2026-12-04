// A go or defer statement whose call is a method taking a closure, as in
// go once.Do(f) and defer r.With(func(...) {...}), reads its receiver at the
// statement, alongside the closure's captures.
package main

import (
	"fmt"
	"sort"
	"sync"
)

type Registry struct {
	mu    sync.Mutex
	names []string
}

func (r *Registry) With(f func(*[]string)) {
	r.mu.Lock()
	defer r.mu.Unlock()
	f(&r.names)
}

type Greeter struct{ prefix string }

func (g Greeter) Run(f func(string) string) { fmt.Println(f(g.prefix)) }

func main() {
	var once sync.Once
	done := make(chan struct{})
	for i := 0; i < 3; i++ {
		go once.Do(func() { close(done) })
	}
	<-done
	fmt.Println("closed once")

	reg := &Registry{}
	var wg sync.WaitGroup
	for _, n := range []string{"b", "a", "c"} {
		wg.Add(1)
		go reg.With(func(names *[]string) {
			defer wg.Done()
			*names = append(*names, n)
		})
	}
	wg.Wait()
	sort.Strings(reg.names)
	fmt.Println(reg.names)

	g := Greeter{"hi"}
	defer g.Run(func(p string) string { return p + " deferred" })
	g.prefix = "changed"
	var local Registry
	defer local.With(func(names *[]string) { fmt.Println("local names", len(*names), (*names)[0]) })
	local.names = append(local.names, "x")
	g.Run(func(p string) string { return p + " now" })
}
