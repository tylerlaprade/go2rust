package main

import "fmt"

// s[low:high:max] of a defined slice type slices the slice its newtype
// holds, and sets its capacity: an append past it copies.

type ints []int

type words []string

type item struct{ N int }

type items []item

func main() {
	// A goroutine makes every variable a locked one.
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)

	l := ints{1, 2, 3, 4}
	s := l[:1:1]
	s = append(s, 99)
	fmt.Println(l, s, len(s), cap(s))
	t := l[1:2:3]
	t = append(t, 50)
	fmt.Println(l, t, cap(t))
	t = append(t, 60)
	fmt.Println(l, t, cap(t))
	w := words{"a", "b", "c"}
	u := w[0:2][0:1:1]
	fmt.Println(u, cap(u))
	full := w[0:2:2]
	full = append(full, "z")
	fmt.Println(w, full)
	its := items{{1}, {2}, {3}}
	part := its[1:2:2]
	part[0].N = 20
	part = append(part, item{30})
	fmt.Println(its[1], part[0], part[1], len(its), cap(part))
	var empty ints
	fmt.Println(len(empty[0:0:0]), cap(l[2:2:4]))
}
