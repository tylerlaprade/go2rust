package main

import "fmt"

// A closure inside a block captures a variable the block declares; the
// variable does not exist before the block.

var gf func(int) (int, int)

func main() {
	{
		x := 4
		a, b := func(i int) (int, int) { return i, x }(2)
		fmt.Println(a, b)
	}
	{
		x := 5
		gf = func(i int) (int, int) { return i, x }
	}
	fmt.Println(gf(3))
	x := "outer"
	{
		x := 6
		f := func() int { return x }
		fmt.Println(f())
	}
	fmt.Println(x)
}
