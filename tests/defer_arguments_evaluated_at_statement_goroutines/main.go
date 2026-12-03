// The arguments of a deferred call and of a go statement's call are
// evaluated at the statement, as Go's spec says: a field, an element, a
// method's result, a call's result or a receive read then, not when the
// deferred call or the goroutine runs.
package main

import (
	"fmt"
	"sync"
)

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
	ch := make(chan int, 2)
	ch <- 7
	ch <- 8
	defer fmt.Println("received at defer:", <-ch)
	fmt.Println("left in channel:", len(ch))
}

func show(wg *sync.WaitGroup, start chan bool, label string, v int, x int, s string) {
	defer wg.Done()
	<-start
	fmt.Println(label, v, x, s)
}

func main() {
	deferred()
	counters := []Counter{{1}}
	xs := []int{10}
	names := map[string]string{"k": "before"}
	var wg sync.WaitGroup
	start := make(chan bool)
	wg.Add(1)
	go show(&wg, start, "go", counters[0].Value(), xs[0], names["k"])
	counters[0].n = 100
	xs[0] = 200
	names["k"] = "after"
	close(start)
	wg.Wait()
}
