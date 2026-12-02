package main

import "fmt"

// A parameter is a variable of its own: assigning to it, or to its fields
// or elements, leaves the caller's value alone, however the function is
// called and wherever the argument comes from.

type seg struct{ label string }

type box struct{ inner seg }

func keep(a, b seg) int { b = seg{"changed"}; b.label += "!"; return len(a.label) }

func set(s seg) { s.label = "changed" }

func main() {
	// A goroutine makes every variable a locked one.
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)

	m := seg{"max"}
	f := func(a, b seg) int { b = seg{"changed"}; return len(a.label) }
	g := func(a, b seg) int { b.label = "field"; return 0 }
	f(seg{"x"}, m)
	g(seg{"y"}, m)
	keep(seg{"z"}, m)
	h := keep
	h(seg{"w"}, m)
	fmt.Println(m)

	n := 5
	inc := func(v int) int { v++; return v }
	inc(n)
	fmt.Println(n)

	setArr := func(a [2]int) int { a[0] = 9; return 0 }
	arr := [2]int{1, 2}
	setArr(arr)
	fmt.Println(arr)

	xs := []seg{{"x0"}}
	p := &seg{"p"}
	b := box{seg{"inner"}}
	ms := map[string]seg{"k": {"mv"}}
	setFn := func(s seg) int { s.label = "changed"; return 0 }
	setFn(xs[0])
	setFn(*p)
	setFn(b.inner)
	setFn(ms["k"])
	set(xs[0])
	set(*p)
	var fs []func(seg) int
	fs = append(fs, setFn)
	fs[0](xs[0])
	fmt.Println(xs, *p, b, ms)
}
