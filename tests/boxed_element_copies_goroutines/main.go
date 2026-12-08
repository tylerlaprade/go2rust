// A struct read from a field or an element and stored in an interface is a
// copy: writing the field or element afterwards leaves the interface's
// value alone, for the program's own interfaces and for interface{}.
package main

import (
	"fmt"
	"sync"
)

type Labeler interface{ Label() string }

type Square struct{ Name string }

func (s Square) Label() string { return "[" + s.Name + "]" }

type Holder struct {
	S  Square
	Ss [2]Square
}

func show(v any) string { return fmt.Sprint(v) }

func main() {
	h := Holder{Square{"f"}, [2]Square{{"a0"}, {"a1"}}}
	sl := []Square{{"s0"}, {"s1"}}
	m := map[string]Square{"k": {"m0"}}
	var x any = h.S
	y := any(sl[0])
	z := []any{h.Ss[1], m["k"]}
	var l Labeler = h.S
	ls := []Labeler{h.Ss[0], sl[0], m["k"]}
	boxed := map[string]any{"e": sl[1]}
	labels := map[int]Labeler{1: h.Ss[1]}
	h.S.Name = "changed"
	h.Ss[0].Name = "changed"
	h.Ss[1].Name = "changed"
	sl[0].Name = "changed"
	sl[1].Name = "changed"
	m["k"] = Square{"changed"}
	fmt.Println(x, y, z, boxed["e"], show(sl[0]))
	fmt.Println(l.Label(), ls[0].Label(), ls[1].Label(), ls[2].Label(), labels[1].Label())

	var wg sync.WaitGroup
	var mu sync.Mutex
	got := make([]any, 2)
	for i := range 2 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			mu.Lock()
			got[i] = sl[i]
			sl[i].Name = "again"
			mu.Unlock()
		}()
	}
	wg.Wait()
	fmt.Println(got, sl)
}
