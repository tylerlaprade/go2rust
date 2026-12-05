package main

import "fmt"

type batch struct {
	Items []any
}

func countAll(groups ...[]any) int {
	n := 0
	for _, g := range groups {
		for range g {
			n++
		}
	}
	return n
}

func main() {
	items := []any{1, "a", nil, 2.5}
	ticks := 0
	for range items {
		ticks++
	}
	fmt.Println(ticks)

	b := batch{Items: []any{"x", "y"}}
	for range b.Items {
		b.Items = append(b.Items, "more")
	}
	fmt.Println(len(b.Items), b.Items)

	fmt.Println(countAll(items, b.Items, nil))

	var empty []any
	for range empty {
		fmt.Println("never")
	}
	fmt.Println("done")
}
