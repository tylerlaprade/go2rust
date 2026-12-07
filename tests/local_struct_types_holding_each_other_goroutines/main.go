// A goroutine builds values of struct types declared in main, one of which
// embeds the other.
package main

import "fmt"

func main() {
	type Point struct{ X, Y int }
	type Labeled struct {
		Point
		Label string
	}
	out := make(chan Labeled)
	go func() {
		l := Labeled{Point{1, 2}, "a"}
		l.X += 10
		out <- l
	}()
	got := <-out
	fmt.Printf("%+v %d\n", got, got.Point.X)
}
