// A struct read from an element of a slice or an array is a copy of the
// element wherever it goes: appended, put in a slice or map literal,
// assigned to a field, sent on a channel, passed, or returned. Writing the
// element afterwards leaves every copy alone.
package main

import (
	"fmt"
	"sync"
)

type Inner struct {
	Name string
	Tags []string
	N    [2]int
}

type Outer struct {
	In  Inner
	Ins [2]Inner
	Sl  []Inner
	M   map[string]Inner
}

func mutate(i Inner) Inner {
	i.Name = "mutated"
	i.N[0] = 99
	return i
}

func (o Outer) First() Inner { return o.Sl[0] }

func firstOf(rows [][2]Inner) [2]Inner { return rows[0] }

func main() {
	o := Outer{In: Inner{Name: "in"}, Ins: [2]Inner{{Name: "a"}, {Name: "b"}}, Sl: []Inner{{Name: "s"}}, M: map[string]Inner{}}
	o.M["k"] = o.In
	o.Sl = append(o.Sl, o.Ins[1])
	arr := []Inner{o.In, o.Sl[0]}
	var o2 Outer
	o2.In = o.Ins[0]
	ch := make(chan Inner, 1)
	ch <- o.Sl[0]
	got := mutate(o.In)
	first := o.First()
	o.In.Name = "X1"
	o.In.N[1] = 7
	o.Ins[0].Name = "X2"
	o.Ins[1].Name = "X3"
	o.Sl[0].Name = "X4"
	fmt.Println(o.M["k"].Name, o.M["k"].N, o.Sl[1].Name, arr[0].Name, arr[1].Name, o2.In.Name, (<-ch).Name, got.Name, o.In.Name, first.Name)

	p := &o.Sl[0]
	p.Name = "viaPtr"
	q := o.Sl[0]
	q.Name = "copy"
	fmt.Println(o.Sl[0].Name, q.Name)

	m2 := map[string][2]Inner{"x": o.Ins}
	o.Ins[0].Name = "X5"
	fmt.Println(m2["x"][0].Name, o.Ins[0].Name)

	rows := [][2]Inner{{{Name: "r0"}, {Name: "r1"}}}
	row := firstOf(rows)
	rows[0][0].Name = "X6"
	fmt.Println(row[0].Name, rows[0][0].Name)

	// Workers each take a copy of their element and then write the
	// element; the copies keep the values they were taken with.
	var wg sync.WaitGroup
	var mu sync.Mutex
	copies := make([]Inner, 2)
	for i := range 2 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			mu.Lock()
			copies[i] = o.Sl[i]
			o.Sl[i].Name = "worker"
			mu.Unlock()
		}()
	}
	wg.Wait()
	fmt.Println(copies[0].Name, copies[1].Name, o.Sl[0].Name, o.Sl[1].Name)
}
