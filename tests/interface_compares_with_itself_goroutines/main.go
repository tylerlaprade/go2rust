package main

import "fmt"

// An interface value compared with itself reads its variable twice. In a
// program with goroutines the variable is behind a lock, which the first
// read must let go of before the second takes it.

type Shape interface{ Area() int }

type Square struct{ side int }

func (s Square) Area() int { return s.side * s.side }

type holder struct{ shape Shape }

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	var s Shape = Square{2}
	t := s
	var other Shape = Square{3}
	h := holder{shape: s}
	fmt.Println(s == s, s != s, s == t, s == other)
	fmt.Println(h.shape == h.shape, h.shape == s)
	var none Shape
	fmt.Println(none == none, none == s)
}
