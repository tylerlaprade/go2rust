package main

import (
	"errors"
	"fmt"
)

// A multiple assignment to *p sets what p points at: *p, ok = <-closed
// makes only m nil, and leaves the map already sent on queued as it was;
// *tail, tail = n, &n.next sets the old tail before tail moves on.

type box struct{ m map[string]int }

var global = map[string]int{"a": 1}

var calls []string

func f() int {
	calls = append(calls, "f")
	return 1
}

func g() *map[string]int {
	calls = append(calls, "g")
	return &global
}

type Node struct {
	v    int
	next *Node
}

func lookup(k string) (*Node, error) {
	if k == "" {
		return nil, errors.New("empty")
	}
	return &Node{v: len(k)}, nil
}

func main() {
	m := map[string]int{"a": 1}
	queued := make(chan map[string]int, 1)
	queued <- m
	closed := make(chan map[string]int)
	close(closed)
	p := &m
	var ok bool
	*p, ok = <-closed
	fmt.Println(m == nil, ok, len(<-queued))

	full := make(chan map[string]int, 1)
	full <- map[string]int{"x": 1, "y": 2}
	*p, ok = <-full
	fmt.Println(len(m), ok)

	var head *Node
	tail := &head
	for i := 1; i <= 3; i++ {
		n := &Node{v: i}
		*tail, tail = n, &n.next
	}
	for n := head; n != nil; n = n.next {
		fmt.Print(n.v, " ")
	}
	fmt.Println()

	var found *Node
	slot := &found
	var err error
	*slot, err = lookup("abc")
	fmt.Println(found.v, err)
	*slot, err = lookup("")
	fmt.Println(found == nil, err)

	// The targets are written left to right: m ends up the second map.
	pm := &m
	*pm, m = map[string]int{"first": 1}, map[string]int{"second": 2}
	fmt.Println(m)
	var tag string
	*pm, tag = map[string]int{"third": 3}, "t"
	fmt.Println(m, tag)

	// A target's operands are read before any slot is set: m["x"] goes
	// into the map m held before *pmm replaced it.
	mm := map[string]int{"old": 1}
	pmm := &mm
	*pmm, mm["x"] = map[string]int{"new": 2}, 3
	fmt.Println(mm)
	var bx box
	pb := &bx.m
	bx.m = map[string]int{}
	arr := [2]int{}
	*pb, arr[1], bx.m["y"] = map[string]int{"z": 1}, 9, 4
	fmt.Println(bx.m, arr)

	// A target before *pp has its operands read before the slot's
	// pointer: f() runs before g().
	order := []int{0, 0}
	order[f()], *g() = 7, nil
	fmt.Println(order, global == nil, calls)

	counts := map[string]int{"k": 1}
	pc := &counts
	*pc, _ = map[string]map[string]int{"o": {"z": 9}}["o"]
	fmt.Println(counts)
}
