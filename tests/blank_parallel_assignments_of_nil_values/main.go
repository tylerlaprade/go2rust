// Blank parallel assignments, _, _ = q, err, of nil errors, interfaces,
// pointers and funcs: the values are used and nothing is read from them,
// as _ = err does, and calls among them still run.
package main

import (
	"errors"
	"fmt"
)

type Shape interface{ Area() float64 }

var calls int

func two() (int, error) { return 1, nil }

func touch() int {
	calls++
	return calls
}

func main() {
	q, err := two()
	_ = err
	_, _ = q, err
	var s Shape
	var a any
	_, _ = a, s
	var p *int
	var f func()
	_, _, _ = p, f, err
	e2 := errors.New("x")
	_, _ = e2, err
	_, _ = touch(), touch()
	_, n := touch(), touch()
	fmt.Println("ok", q, calls, n, err == nil, s == nil, a == nil, p == nil, f == nil)
}
