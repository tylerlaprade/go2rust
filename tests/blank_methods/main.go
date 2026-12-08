// A type may declare any number of methods named _, and a package any
// number of functions named _: none can be called, so none runs.
package main

import "fmt"

type T struct{ n int }

func (T) _() {
	panic("blank method called")
}

func (T) _() {
	panic("second blank method called")
}

func (*T) _(x int) int {
	return x
}

func (t T) Value() int { return t.n }

func _() {
	panic("blank function called")
}

func _(s string) string {
	return s + s
}

type Valuer interface{ Value() int }

func main() {
	var v Valuer = T{3}
	fmt.Println(v.Value())
	p := &T{4}
	fmt.Println(p.Value())
}
