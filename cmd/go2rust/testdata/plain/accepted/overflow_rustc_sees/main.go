package main

import (
	"fmt"
	"os"
)

const top int8 = 127

type pair struct{ a, b int8 }

func (p pair) sum() int8 {
	least := int8(-128)
	return p.a + p.b - least - 1
}

func named() (n uint8) {
	n--
	return
}

func branches(n int) int8 {
	a := int8(100)
	if n > 100 {
		return a
	}
	a *= 2
	if n > 0 {
		a = top
		a++
	}
	return a
}

func loop() int32 {
	var total int32
	for i := 0; i < 3; i++ {
		x := int32(2147483647)
		total += x + 1
	}
	return total
}

func main() {
	fmt.Println(len(os.Args) > 0)
	x := top
	fmt.Println(x+1, -(x + 1), x*x)
	p := pair{b: 127}
	p.a = 120
	fmt.Println(p.a+p.b, p.sum(), named(), branches(1), loop())
	list := [3]uint8{1: 200, 2: 100}
	fmt.Println(list[1]+list[2], list[0]-list[2])
	wide := 456
	fmt.Println(int8(wide)*2, uint16(wide)*uint16(wide))
}
