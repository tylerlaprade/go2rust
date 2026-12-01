package main

import "fmt"

// A pointer whose type's String has a pointer receiver prints through
// String inside nested slices, maps with array keys, package-level maps
// and slices, and from a fmt.Stringer, a nil one as <nil>. A String that
// returns a defined string type is no fmt.Stringer.

type Item struct{ N int }

func (i *Item) String() string { return fmt.Sprint("item", i.N) }

type Label string

type Tags []int

func (t *Tags) String() Label { return "tags" }

type Handlers map[string]func()

func (h *Handlers) String() string { return fmt.Sprint(len(*h), " handlers") }

type Box[T any] struct{ V T }

func (b *Box[T]) String() string { return fmt.Sprint("box ", b.V) }

type Grid struct {
	Rows [][]*Item
}

var registry = map[string]*Item{"a": {1}}

var gauges []*Gauge

type Gauge struct{ L int }

func (g *Gauge) String() string { return fmt.Sprint("gauge", g.L, "/", len(gauges)) }

type Panel struct{ List []*Gauge }

func main() {
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)
	it := &Item{2}
	fmt.Println(Grid{[][]*Item{{it}, {it, nil}}})
	fmt.Println(map[[1]int]*Item{{1}: it})
	fmt.Println(any(&Tags{1}))
	h := Handlers{"x": func() {}}
	var s fmt.Stringer = &h
	fmt.Println(s)
	var bs fmt.Stringer = &Box[int]{7}
	fmt.Println(bs)
	fmt.Println(registry)
	gauges = []*Gauge{{1}, {2}}
	fmt.Println(Panel{gauges})
	fmt.Println(gauges)
	var nilItem *Item
	var ns fmt.Stringer = nilItem
	fmt.Println(ns)
}
