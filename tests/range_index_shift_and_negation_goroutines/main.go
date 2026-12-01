package main

import "fmt"

// A range index is a Go int, though Rust holds it as a usize: shifted,
// negated or complemented, it gives an int too.

func main() {
	// A goroutine makes every variable a locked one.
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)

	ns := []int{4, 5, 9}
	for i, n := range ns {
		if i+1 < n && i*2 != n && i<<1 < n && n>>i > 0 && i%2 == 0 {
			fmt.Println(i, n, i<<2, i|1, -i, ^i, i>>1)
		}
		x := i << 1
		y := i + n
		fmt.Println(x+n, y, -i+n, ^i)
	}
	for i := range 3 {
		fmt.Print(i<<3, -i, " ")
	}
	fmt.Println()
	for i := range "ab" {
		fmt.Print(i<<1+1, " ")
	}
	fmt.Println()
}
