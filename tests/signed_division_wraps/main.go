// The smallest signed integer divided by -1 wraps to itself, and its
// remainder is 0, in every form of division Go has: / and %, /= and %=,
// of each signed width, of a defined type, of a slice element and of a
// map element. Division by zero still panics with Go's message (#460).
package main

import (
	"fmt"
	"math"
)

type Count int

type Small int8

var global = int64(-1)

func div(a, b int) (int, int) { return a / b, a % b }

func main() {
	a := int64(math.MinInt64)
	b := int64(-1)
	fmt.Println(a/b, a%b)
	fmt.Println(div(math.MinInt, -1))
	x := int32(math.MinInt32)
	x /= -1
	fmt.Println(x)
	y := math.MinInt
	y %= -1
	fmt.Println(y)
	xs := []int8{math.MinInt8}
	xs[0] /= int8(b)
	fmt.Println(xs[0])
	c := Count(math.MinInt)
	fmt.Println(c/Count(-1), c%Count(-1))
	s := Small(math.MinInt8)
	s /= Small(-1)
	fmt.Println(s)
	fmt.Println(a/global, 7/b, 9/2, a/(b*1))
	m := map[string]int{"k": math.MinInt}
	m["k"] /= -1
	fmt.Println(m["k"])
	z := 0
	defer func() { fmt.Println("recovered:", recover()) }()
	fmt.Println(a / int64(z))
}
