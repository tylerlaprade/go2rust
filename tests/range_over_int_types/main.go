// A range over an integer gives a variable of the integer's Go type, int
// for a constant or a len, whatever the body does with it: boxes it, uses
// it as an index or multiplies it with an int (#484).
package main

import "fmt"

const n = 2

// run's closure captures i, and the range in it declares an i of its own.
func run(i int) {
	f := func() {
		fmt.Println(i)
		for i := range 1 {
			x := any(i)
			fmt.Println(x)
		}
	}
	f()
}

func main() {
	xs := []int{10, 20, 30}
	for i := range 3 {
		var y any = i
		fmt.Printf("%T %d\n", y, xs[i])
		fmt.Println(any(i))
	}
	for i := range len(xs) {
		fmt.Println(xs[i] * i)
	}
	for i := range n {
		fmt.Println(i + 1)
	}
	var k int8 = 2
	for i := range k {
		fmt.Printf("%T %v\n", i, any(i))
	}
	total := 0
	for i := range 4 {
		total += i
	}
	fmt.Println(total)
	run(99)
}
