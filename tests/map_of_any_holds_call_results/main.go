package main

import "fmt"

// A map of any holds what calls return, a func value, struct, slice, array
// or map, boxed as any, as a []any does.

type Fn func(int) int

func double(x int) int { return x * 2 }

func mk(n int) Fn { return func(x int) int { return x + n } }

type P struct{ X int }

func mkP() P           { return P{4} }
func mkS() []int       { return []int{1, 2} }
func mkA() [2]string   { return [2]string{"a", "b"} }
func mkM() map[int]int { return map[int]int{1: 1} }

func main() {
	var v any = Fn(double)
	xs := []any{Fn(double), mk(3), 7}
	m := map[string]any{"d": Fn(double), "a": mk(10), "n": 1, "p": mkP(), "s": mkS(), "arr": mkA(), "m": mkM()}
	var w any = mk(1)
	fmt.Println(v.(Fn)(5), xs[1].(Fn)(1), m["a"].(Fn)(2), w.(Fn)(0))
	if f, ok := m["n"].(Fn); !ok {
		fmt.Println("n is not Fn", f == nil)
	}
	switch g := xs[0].(type) {
	case Fn:
		fmt.Println("Fn", g(21))
	}
	fmt.Println(m["p"], m["s"], m["arr"], m["m"], m["p"].(P).X)
}
