package main

import "fmt"

// A type assertion to a defined slice, array or map type gives the newtype
// value itself. len, cap, an index and range read it as they read any
// other value of the type; len of an array is a constant, which doesn't
// evaluate an assertion without a call.

type names []string

type grid [3]int

type table map[string]int

type Shower interface{ Show() string }

func (n names) Show() string { return fmt.Sprint("names", len(n)) }

func get() names { return names{"x", "y"} }

var asserted int

func box(v any) any { asserted++; return v }

func main() {
	// A goroutine makes every variable a locked one.
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)

	var top any = names{"top"}
	fmt.Println(len(top.(names)), cap(top.(names)) >= 1, top.(names)[0])
	var g any = grid{1, 2, 3}
	fmt.Println(len(g.(grid)), g.(grid)[2], len(box(g).(grid)), asserted)
	var t any = table{"a": 1}
	fmt.Println(len(t.(table)), t.(table)["a"], len(box(t).(table)))
	fmt.Println(len(get()), get()[1], len(box(top).(names)))
	for i, s := range top.(names) {
		fmt.Println(i, s)
	}
	for k, v := range t.(table) {
		fmt.Println(k, v)
	}
	var sh Shower = names{"p", "q", "r"}
	fmt.Println(len(sh.(names)), sh.(names)[2], sh.Show())
	// len of an array is a constant: the assertion isn't evaluated.
	var none any
	fmt.Println(len(none.(grid)))
	var empty []any
	fmt.Println(len(empty[len("a")].(grid)), len(empty[0].(grid)))
	defer func() { fmt.Println("recovered:", recover() != nil) }()
	fmt.Println(len(none.(names)))
}
