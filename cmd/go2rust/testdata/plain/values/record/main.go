package main

import "fmt"

type Pair struct{ X, Y int }

func shift(a, b *Pair) {
	a.X++
	b.Y += a.X
}
func main() {
	point := Pair{2, 3}
	a, b := &point, &point
	x := &a.X
	saved := point
	shift(a, b)
	fmt.Println(*x, b.Y, a == b)
	*a = Pair{8, 9}
	*x++
	fmt.Println(b.X, b.Y, saved.X, saved.Y, x == &b.X)
}
