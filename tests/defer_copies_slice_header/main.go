// defer f(xs) and defer fmt.Println(xs) copy the slice's header when the
// defer statement runs, as Go evaluates a deferred call's arguments then: a
// later xs = append(xs, 3) or xs = nil leaves the deferred call's xs as it
// was, and the two still share the elements (#474).
package main

import "fmt"

func show(tag string, xs []int) { fmt.Println(tag, xs, len(xs)) }

func invoke(f func()) { f() }

func report(xs []int, n int) { fmt.Println("report", xs, n) }

func run() {
	xs := []int{1, 2}
	defer show("deferred", xs)
	defer fmt.Println("println", xs)
	defer func() { fmt.Println("closure", xs) }()
	// A callback passed to the deferred call keeps the variable, and
	// another argument reads the slice when the defer runs.
	defer invoke(func() { fmt.Println("invoked", len(xs)) })
	defer report(xs, len(xs))
	xs[0] = 10
	xs = append(xs, 3)
	xs = nil
	fmt.Println("body", xs)
}

func grow() (out []string) {
	words := []string{"a"}
	defer func(w []string) { out = append(w, "z") }(words)
	words = append(words, "b")
	return words
}

func main() {
	run()
	fmt.Println(grow())
}
