package main

import "fmt"

// A value read from a variable into an element of an interface slice
// literal is copied under its own lock, which ends before the next element
// is written or the slice is printed. Printing &it through its String
// locks it again.

type Item struct{ N int }

func (i Item) String() string { return fmt.Sprint("item", i.N) }

type Pair struct{ A, B int }

type Shape interface{ Area() int }

type Square struct{ Side int }

func (s Square) Area() int { return s.Side * s.Side }

func main() {
	// A goroutine makes every variable a locked one.
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)

	it := Item{5}
	fmt.Println([]any{it, &it})
	fmt.Println([]any{&it, it, it})

	pr := Pair{1, 2}
	both := []any{pr, &pr}
	fmt.Println(both[0], *both[1].(*Pair))

	n := 3
	fmt.Println([]any{n, &n}[0], *[]any{n, &n}[1].(*int))

	sq := Square{3}
	shapes := []Shape{sq, &sq}
	for _, s := range shapes {
		fmt.Println(s.Area())
	}
	fmt.Println([]fmt.Stringer{it, &it})
}
