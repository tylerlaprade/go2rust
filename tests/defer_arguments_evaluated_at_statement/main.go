// The arguments of a deferred call are evaluated at the defer statement, as
// Go's spec says: a field, an element, a method's result or a call's result
// read then, not when the deferred call runs.
package main

import "fmt"

type Counter struct{ n int }

func (c Counter) Value() int { return c.n }
func (c *Counter) Inc()      { c.n++ }

type Box struct{ items []string }

func get(xs []int, i int) int { return xs[i] }

var calls int

func next() int {
	calls++
	return calls * 10
}

func report(label string, v ...int) {
	fmt.Println(label, v)
}

func deferred() {
	counters := []Counter{{1}, {2}}
	xs := []int{10, 20}
	for i := range counters {
		defer fmt.Println("deferred", i, counters[i].Value(), get(xs, i), xs[i], counters[i].n)
		counters[i].Inc()
		xs[i]++
	}
	b := &Box{items: []string{"a"}}
	defer fmt.Println("items then:", len(b.items), b.items[0])
	b.items = append(b.items, "b")
	b.items[0] = "z"
	defer report("next", next(), next())
	fmt.Println("calls before return:", calls)
}

func main() {
	deferred()
}
