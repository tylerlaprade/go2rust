package main

import "fmt"

// Go types named like traits Rust's prelude brings in, which the generated
// code also names, as in dyn Fn(...) + Send + Sync and impl Clone for.

type Fn func(int) int

type Iterator struct {
	items []string
	pos   int
}

func (it *Iterator) Next() (string, bool) {
	if it.pos >= len(it.items) {
		return "", false
	}
	it.pos++
	return it.items[it.pos-1], true
}

type Default struct {
	Name  string
	Level int
}

type Clone interface {
	Copy() Clone
	Label() string
}

type Sheep struct{ name string }

func (s Sheep) Copy() Clone   { return Sheep{s.name + "'"} }
func (s Sheep) Label() string { return s.name }

type Send chan string

type From map[string]int

func apply(fs []Fn, x int) int {
	for _, f := range fs {
		x = f(x)
	}
	return x
}

func main() {
	fs := []Fn{func(x int) int { return x + 1 }, func(x int) int { return x * 3 }}
	var g Fn = func(x int) int { return x * 3 }
	fmt.Println(apply(fs, 4), g(2))

	it := &Iterator{items: []string{"a", "b"}}
	for s, ok := it.Next(); ok; s, ok = it.Next() {
		fmt.Print(s, " ")
	}
	fmt.Println()

	d := Default{Name: "x"}
	var zero Default
	fmt.Printf("%+v %+v %v\n", d, zero, d == zero)

	var c Clone = Sheep{"dolly"}
	c2 := c.Copy().Copy()
	fmt.Println(c.Label(), c2.Label())

	ch := make(Send, 1)
	ch <- "hi"
	fmt.Println(<-ch)

	m := From{"a": 1}
	m["b"] = 2
	fmt.Println(m, len(m))
}
