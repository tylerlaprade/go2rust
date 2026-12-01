package main

import (
	"fmt"

	"example.com/anyslicedep/p"
)

// A defined []any of another package holds boxed elements too. A type
// declared as it, Other, holds a p.List and prints through its Display.

type Other p.List

func main() {
	pl := p.List{true, "x"}
	fmt.Println(pl, pl[1], len(pl))
	m := p.Make()
	m = append(m, 3.5)
	fmt.Println(m, m[0])
	for i, e := range m {
		fmt.Println(i, e)
	}
}
