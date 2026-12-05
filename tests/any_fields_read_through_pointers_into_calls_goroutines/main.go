package main

import "fmt"

// A call that takes fn.body, an any field read through a pointer, may read
// fn again, as a recursive evaluator does: the read lets go of fn before
// the call runs. The goroutine makes the program use thread-safe cells,
// where holding fn would wait on itself.

type Lambda struct {
	name string
	body any
	next *Lambda
}

func eval(fn *Lambda, x any, depth int) string {
	if depth == 0 {
		return fmt.Sprint(x)
	}
	return fn.name + "(" + eval(fn, fn.body, depth-1) + ")"
}

func walk(l *Lambda, v any) []any {
	if l == nil {
		return []any{v}
	}
	return append([]any{v}, walk(l.next, l.next.bodyOr(v))...)
}

func (l *Lambda) bodyOr(v any) any {
	if l == nil {
		return v
	}
	return l.body
}

func show(vs ...any) string { return fmt.Sprint(vs...) }

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	f := &Lambda{name: "f", body: 42}
	fmt.Println(eval(f, f.body, 3))
	g := &Lambda{name: "g", body: "x", next: &Lambda{name: "h", body: 1.5}}
	fmt.Println(walk(g, g.body))
	fmt.Println(show(g.body, g.next.body, eval(g.next, g.next.body, 1)))
}
