package main

import "fmt"

type Ints []int

type Counts map[string]int

type Holder struct {
	ints   Ints
	counts Counts
}

var globalCounts = Counts{"g": 1}

var globalInts = Ints{1, 2}

func none() Counts { return nil }

func writeNil(c Counts) (err error) {
	defer func() {
		if r := recover(); r != nil {
			err = fmt.Errorf("%v", r)
		}
	}()
	c["x"] = 1
	return nil
}

// The same program with a goroutine, so every value is behind a lock.
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	// A variable of a defined slice or map type set to nil reads as its
	// type's nil value: equal to nil, empty, and a map write panics.
	c := Counts{"a": 1}
	c = nil
	ns := Ints{1}
	ns = nil
	fmt.Println(c == nil, ns == nil, len(c), c["q"], len(ns), c, ns)
	for k := range c {
		fmt.Println("unexpected", k)
	}
	fmt.Println(writeNil(c))
	ns = append(ns, 4)
	c = Counts{}
	c["b"] = 2
	fmt.Println(ns, c)

	// Through a closure that captures it.
	clearAll := func() { c, ns = nil, nil }
	clearAll()
	fmt.Println(c == nil, ns == nil, len(c), len(ns))

	// Package-level variables.
	fmt.Println(globalCounts, globalInts)
	globalCounts = nil
	globalInts = nil
	fmt.Println(globalCounts == nil, globalInts == nil, len(globalCounts), len(globalInts))
	globalCounts = Counts{"h": 2}
	fmt.Println(globalCounts)

	// Struct fields.
	h := Holder{ints: Ints{1}, counts: Counts{"f": 1}}
	h.ints = nil
	h.counts = nil
	fmt.Println(h.ints == nil, h.counts == nil, len(h.ints), len(h.counts))
	p := &Holder{ints: Ints{2}, counts: Counts{"p": 2}}
	p.ints, p.counts = nil, nil
	fmt.Println(p.ints == nil, p.counts == nil, len(p.ints), len(p.counts))

	// Parallel assignments of literals, slices and nil.
	var x int
	ns, x = Ints{6}, 1
	fmt.Println(ns, x)
	ns, x = make(Ints, 2), 2
	fmt.Println(ns, x)
	ns = Ints{1, 2, 3}
	ns, x = ns[:1], 3
	fmt.Println(ns, x)
	c, x = Counts{"d": 4}, 4
	fmt.Println(c, x)
	c, x = make(Counts), 5
	fmt.Println(c, x)
	ns, c = append(ns, 9), nil
	fmt.Println(ns, c == nil, len(c))
	c = none()
	fmt.Println(c == nil, len(c))
	fmt.Println(size(nil), size(Counts{"s": 1}))
	lit := Holder{ints: nil, counts: nil}
	fmt.Println(lit.ints == nil, lit.counts == nil, len(lit.ints), len(lit.counts))
}

func size(c Counts) int {
	if c == nil {
		return -1
	}
	return len(c)
}
