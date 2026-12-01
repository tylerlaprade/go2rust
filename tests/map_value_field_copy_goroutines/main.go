package main

import "fmt"

// A map entry assigned from a struct field holds a copy of the field's
// value: a later write to the field leaves the entry as it was (#409).
// A goroutine runs first, so every value lives in a lock.

type K struct{ x int }

type Inner struct{ n int }

type Base struct{ id string }

type Outer struct {
	Base
	in    Inner
	arr   [2]int
	name  string
	items []int
	p     *K
}

var global = K{7}

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	s := K{1}
	m := map[string]int{}
	m["a"] = s.x
	s.x = 2
	arr := [1]K{{1}}
	m["b"] = arr[0].x
	arr[0].x = 3
	ps := []K{{4}}
	m["c"] = ps[0].x
	ps[0].x = 5
	ptr := &K{6}
	m["d"] = ptr.x
	ptr.x = 60
	m["e"] = global.x
	global.x = 70
	fmt.Println(m)

	o := Outer{Base: Base{"b1"}, in: Inner{1}, arr: [2]int{1, 2}, name: "n1", items: []int{1}, p: &K{1}}
	inners := map[string]Inner{}
	inners["i"] = o.in
	o.in.n = 9
	arrs := map[string][2]int{}
	arrs["a"] = o.arr
	o.arr[0] = 9
	names := map[string]string{}
	names["n"] = o.name
	names["id"] = o.id
	names["id2"] = o.Base.id
	o.name = "n2"
	o.id = "b2"
	nested := map[string]int{}
	nested["n"] = o.in.n
	o.in.n = 10
	slices := map[string][]int{}
	slices["s"] = o.items
	o.items = []int{2, 3}
	ptrs := map[string]*K{}
	ptrs["p"] = o.p
	o.p = &K{2}
	fmt.Println(inners, arrs, names, nested, slices, ptrs["p"].x)

	parens := map[string]Inner{}
	parens["p"] = (o.in)
	o.in.n = 11
	fmt.Println(parens["p"].n)

	ks := map[int]K{}
	holder := struct{ k K }{K{1}}
	ks[0] = holder.k
	holder.k.x = 5
	fmt.Println(ks)
}
