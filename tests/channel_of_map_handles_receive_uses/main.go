package main

// A map received from a channel of maps is the sent map wherever the
// receive is used: printed, ranged over, indexed, passed on (#346).

import (
	"fmt"
	"sort"
)

type pipe struct {
	ch chan map[string]int
}

type Counts map[string]int

func count(m map[string]int) int {
	return len(m)
}

func keys(m map[string]int) []string {
	out := []string{}
	for k := range m {
		out = append(out, k)
	}
	sort.Strings(out)
	return out
}

func main() {
	ch := make(chan map[string]int, 4)
	m := map[string]int{"a": 1}

	p := pipe{ch: make(chan map[string]int, 1)}
	p.ch <- m
	got := <-p.ch
	got["b"] = 2
	fmt.Println(len(m))

	ch <- m
	fmt.Println(<-ch)

	ch <- m
	for k, v := range <-ch {
		if k == "a" {
			fmt.Println(k, v)
		}
	}

	ch <- m
	fmt.Println((<-ch)["b"])

	ch <- m
	fmt.Println(count(<-ch))

	ch <- m
	all := []map[string]int{}
	all = append(all, <-ch)
	all[0]["c"] = 3
	fmt.Println(len(m), keys(m))

	other := make(chan map[string]int, 1)
	other <- m
	ch <- <-other
	fwd := <-ch
	fwd["d"] = 4
	fmt.Println(len(m))

	var recv <-chan map[string]int = ch
	ch <- nil
	fmt.Println(len(ch), (<-recv) == nil)

	cc := make(chan Counts, 1)
	cc <- Counts{"x": 1}
	c := <-cc
	c["y"] = 2
	fmt.Println(len(c))

	sel := make(chan map[string]int, 1)
	select {
	case sel <- m:
		fmt.Println("sent")
	}
	back := <-sel
	back["e"] = 5
	fmt.Println(len(m))

	var later map[string]int
	ch <- m
	later = <-ch
	var ok bool
	ch <- nil
	later, ok = <-ch
	fmt.Println(later == nil, ok, len(m))
	close(ch)
	later, ok = <-ch
	fmt.Println(later == nil, ok)
}
