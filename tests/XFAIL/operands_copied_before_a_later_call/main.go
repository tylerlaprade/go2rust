package main

import "fmt"

type pair struct{ a, b int }

type large struct {
	first int
	rest  [16]int
}

var x = 1

func next() int {
	x++
	return x
}

func main() {
	x = 1
	fmt.Println("bool", x == 1, next())
	x = 1
	fmt.Println("int", x+1, next())
	x = 1
	fmt.Println("int8", int8(x), next())
	x = 1
	fmt.Println("struct", pair{x, x}, next())
	x = 1
	fmt.Println("array", [2]int{x, x}, next())
	x = 1
	fmt.Println("complex", complex64(complex(float32(x), 0)), next())

	pairs := map[pair]int{{1, 1}: 100, {2, 2}: 200}
	x = 1
	fmt.Println("struct key", pairs[pair{x, x}]+next())
	floats := map[float64]int{1: 100, 2: 200}
	x = 1
	fmt.Println("float key", floats[float64(x)]+next())
	bytes := map[uint8]int{1: 100, 2: 200}
	x = 1
	fmt.Println("byte key", bytes[uint8(x)]+next())
	ints := map[int]int{1: 100, 2: 200}
	x = 1
	fmt.Println("int key", ints[x*1]+next())
	larges := map[int]large{1: {first: 100}, 2: {first: 200}}
	x = 1
	fmt.Println("large element", larges[x*1].first+next())
}
