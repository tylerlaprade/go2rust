package main

import (
	"fmt"

	"example.com/anyslicedepgoroutines/p"
)

// A defined []any of another package holds boxed elements too. A type
// declared as it, Other, holds a p.List and prints through its Display.

type Other p.List

func main() {
	// A goroutine makes every variable a locked one.
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)

	pl := p.List{true, "x"}
	fmt.Println(pl, pl[1], len(pl))
	m := p.Make()
	m = append(m, 3.5)
	fmt.Println(m, m[0])
	for i, e := range m {
		fmt.Println(i, e)
	}
}
