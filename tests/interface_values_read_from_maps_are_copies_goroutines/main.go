// An interface value read out of a map, a slice or a struct is a copy:
// assigning the variable a new value, as a middleware chain wrapping a
// handler does, leaves the entry as it was. The goroutine makes the program
// use thread-safe cells.
package main

import "fmt"

type Namer interface{ Name() string }

type A struct{}
type B struct{ inner Namer }

func (A) Name() string   { return "a" }
func (b B) Name() string { return "b(" + b.inner.Name() + ")" }

type Holder struct{ N Namer }

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	m := map[string]Namer{"k": A{}}
	h, ok := m["k"]
	h = B{h}
	fmt.Println(ok, h.Name(), m["k"].Name())
	g := m["k"]
	g = B{g}
	fmt.Println(g.Name(), m["k"].Name())
	for k, v := range m {
		v = B{v}
		fmt.Println(k, v.Name(), m[k].Name())
	}
	s := []Namer{A{}}
	x := s[0]
	x = B{x}
	fmt.Println(x.Name(), s[0].Name())
	hold := &Holder{A{}}
	n := hold.N
	n = B{n}
	fmt.Println(n.Name(), hold.N.Name())
	for i := 0; i < 2; i++ {
		w, _ := m["k"]
		w = B{w}
		fmt.Println(i, w.Name())
	}
	am := map[string]any{"v": 1}
	v, _ := am["v"]
	v = "changed"
	fmt.Println(v, am["v"])
}
