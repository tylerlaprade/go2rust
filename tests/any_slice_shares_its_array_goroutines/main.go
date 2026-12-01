package main

import (
	"fmt"
	"sort"
)

// A slice of a []any shares its array, as any other slice does: a write
// through one is seen through the other, and an append with room left
// stores into the array. An append to a full slice copies it first.

func main() {
	// A goroutine makes every variable a locked one.
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)

	l := []any{1, 2, 3}
	t := l[:2]
	t[0] = 9
	fmt.Println(l[0], t[0])
	u := l[:1]
	u = append(u, 7)
	fmt.Println(l, u)
	full := l[:1:1]
	full = append(full, 99)
	fmt.Println(l, full)
	for i, v := range l {
		if i == 0 {
			l[2] = "changed"
		}
		fmt.Print(v, " ")
	}
	fmt.Println()
	vals := []any{3, 1, 2}
	sub := vals[1:]
	sort.Slice(sub, func(i, j int) bool { return sub[i].(int) < sub[j].(int) })
	fmt.Println(vals, sub)
	var parts [][]any
	parts = append(parts, l[:1], l[1:])
	parts[1][0] = "mid"
	fmt.Println(l, parts)
	// A channel or a function held there has no copy of its own: a full
	// slice still appends, and its channel is the same channel.
	ch := make(chan int, 1)
	withChan := []any{ch, func() int { return 3 }}
	grown := append(withChan, 1)
	grown[0].(chan int) <- 9
	fmt.Println(len(grown), <-ch, grown[1].(func() int)(), grown[2])
}
