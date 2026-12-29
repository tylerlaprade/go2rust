package main

import (
	"fmt"
)

func main() {
	var a int8 = 127
	a++
	var b uint8
	b--
	var c int32 = -2147483648
	d := -c
	c--
	var e uint16 = 60000
	e *= 3
	var f int64 = -9223372036854775808
	g := f / int64(a/a*-1)
	h := f % int64(a/a*-1)
	fmt.Println(a, b, c, d, e, f, g, h, -b, ^b, -a, a-1, int8(e), uint64(f), a<<3, a>>1, b>>1)
}
