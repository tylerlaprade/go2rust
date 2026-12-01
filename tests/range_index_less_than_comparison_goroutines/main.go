package main

import "fmt"

// A range index is a usize the comparison casts to Go's int, which Rust
// reads as the start of generic arguments before < and <<, so the cast is
// grouped: (i as i64) < 2.

type ints []int

func main() {
	// A goroutine makes every variable a locked one.
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)

	xs := []int{5, 6, 7}
	for i, x := range xs {
		if i < 2 {
			fmt.Println(i, x)
		}
		if i <= 0 || i<<1 > 3 {
			fmt.Println("edge", i)
		}
	}
	named := ints{8, 9}
	for i := range named {
		if i < 1 {
			fmt.Println("named", i, named[i])
		}
	}
	for i, r := range "héllo" {
		if i < 2 {
			fmt.Println(i, string(r))
		}
	}
	total := 0
	for i := range 4 {
		if i < 3 {
			total += i
		}
	}
	fmt.Println(total)
}
