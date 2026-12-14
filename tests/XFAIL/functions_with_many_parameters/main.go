package main

import (
	"fmt"
	"reflect"
)

// Go puts no limit on a function's parameters: a function of twenty is
// a value like any other, printed, compared with nil and called through
// reflect.
func sum(a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p, q, r, s, t int) int {
	return a + b + c + d + e + f + g + h + i + j + k + l + m + n + o + p + q + r + s + t
}

func main() {
	fn := sum
	fmt.Println(fn(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20))
	var x any = fn
	fmt.Printf("%T\n", x)
	g := x.(func(int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int) int)
	fmt.Println(g != nil, reflect.TypeOf(x).NumIn())
	args := make([]reflect.Value, 20)
	for i := range args {
		args[i] = reflect.ValueOf(i)
	}
	fmt.Println(reflect.ValueOf(x).Call(args)[0].Int())
}
