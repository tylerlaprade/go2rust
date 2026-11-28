package main

import "fmt"

// Every write to a nil map panics with Go's message, whatever holds the
// map: a parameter, a field, an element or a captured variable (#350).
type holder struct{ m map[string]int }

func try(name string, f func()) {
	defer func() { fmt.Println(name, "recovered:", recover()) }()
	f()
}

func write(m map[string]int) { m["a"] = 1 }

// key traces its call: Go evaluates it even when the map it indexes is nil.
func key() string {
	fmt.Println("key called")
	return "k"
}

func bump(m map[string]int) { m["a"]++ }

func add(m map[string]int) { m["a"] += 2 }

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	// Each write goes to a nil map of its own: in goroutine mode a panic
	// under a map's lock still poisons it for the next access (#341).
	var m, m1, m2, m3, m4 map[string]int
	try("param", func() { write(m1) })
	try("inc", func() { bump(m2) })
	try("add", func() { add(m3) })
	var h holder
	try("field", func() { h.m["x"] = 1 })
	hp := &holder{}
	try("pointer field", func() { hp.m["x"] = 1 })
	mm := map[string]map[string]int{"x": nil}
	try("nested", func() { mm["x"]["k"] = 1 })
	var s []map[string]int = make([]map[string]int, 1)
	try("element", func() { s[0]["k"] = 1 })
	try("closure", func() { m4["c"] = 3 })
	var nested map[string][]int
	try("slice value", func() { nested["k"] = append(nested["k"], 1) })
	var lists map[string][]int
	grown := append(lists[key()], 1)
	fmt.Println(grown, lists == nil)
	delete(m, "a")
	fmt.Println(len(m), m["a"], m == nil)
}
