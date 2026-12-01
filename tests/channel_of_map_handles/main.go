package main

// A channel of maps carries the map itself, so the receiver shares it, and
// a nil map, or a receive from a closed channel, gives a nil map (#346).

import "fmt"

func produce(ch chan<- map[string]int, n int) {
	for i := 0; i < n; i++ {
		ch <- map[string]int{"i": i}
	}
	close(ch)
}

func first(ch <-chan map[string]int) map[string]int {
	return <-ch
}

type holder struct {
	m map[string]int
}

func main() {
	ch := make(chan map[string]int, 1)
	m := map[string]int{"a": 1}
	ch <- m
	r := <-ch
	r["b"] = 2
	fmt.Println(len(m), m["b"])

	ch <- nil
	n := <-ch
	fmt.Println(n == nil, len(n))

	ch <- m
	fmt.Println(len(<-ch))

	ch <- m
	var assigned map[string]int
	assigned = <-ch
	assigned["c"] = 3
	fmt.Println(len(m))

	ch <- m
	h := holder{}
	h.m = <-ch
	h.m["d"] = 4
	fmt.Println(len(m))

	ch <- m
	got := first(ch)
	got["e"] = 5
	fmt.Println(len(m))

	close(ch)
	z, ok := <-ch
	fmt.Println(z == nil, ok)
	fmt.Println(<-ch == nil)

	out := make(chan map[string]int)
	go produce(out, 3)
	total := 0
	for mm := range out {
		total += mm["i"]
		mm["seen"] = 1
	}
	fmt.Println(total)

	other := make(chan map[string]int)
	close(other)
	arr := [1]map[string]int{}
	select {
	case m2, ok := <-other:
		arr[0] = m2
		fmt.Println(ok, arr[0] == nil)
	}

	results := make(chan map[string]int, 2)
	shared := map[string]int{}
	results <- shared
	results <- shared
	(<-results)["x"] = 1
	v := <-results
	v["y"] = 2
	fmt.Println(len(shared))

	sel := make(chan map[string]int, 1)
	sel <- shared
	select {
	case got := <-sel:
		got["z"] = 3
	}
	fmt.Println(len(shared))

	nilCh := make(chan map[string]int, 1)
	nilCh <- nil
	select {
	case got, ok := <-nilCh:
		fmt.Println(got == nil, ok)
	}
}
