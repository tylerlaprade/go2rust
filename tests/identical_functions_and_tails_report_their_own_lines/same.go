package main

import "fmt"

//go:noinline
func twinA(xs []int, i int) int {
	xs[0]++
	return xs[i] * 3
}

//go:noinline
func twinB(xs []int, i int) int {
	xs[0]++
	return xs[i] * 3
}

type meters int
type feet int

//go:noinline
func (m *meters) check(n int) int { return n / int(*m) }

//go:noinline
func (f *feet) check(n int) int { return n / int(*f) }

func generic[T any](xs []T, i int) T { return xs[i] }

//go:noinline
func ternary(a bool, m map[string]int) {
	if a {
		m["x"] = 1
	} else {
		m["y"] = 2
	}
}

//go:noinline
func loop(xs []int, k int) (s int) {
	for i := range 4 {
		if k == 1 {
			s += xs[i+k]
		} else {
			s += xs[i+k]
		}
	}
	return
}

//go:noinline
func many(k int, xs []int) int {
	switch k {
	case 0:
		return xs[k+3]
	case 1:
		return xs[k+3]
	case 2:
		return xs[k+3]
	case 3:
		return xs[k+3]
	case 4:
		panic(k)
	case 5:
		panic(k)
	default:
		panic(fmt.Errorf("k %d", k))
	}
}

func others(n int) {
	one := []int{1}
	try("twin", "a", func() { twinA(one, 2+n) })
	try("twin", "b", func() { twinB(one, 2+n) })
	var m meters
	var f feet
	try("method", "a", func() { m.check(n) })
	try("method", "b", func() { f.check(n) })
	try("generic", "a", func() { generic([]string{}, n) })
	try("generic", "b", func() { generic([]error{}, n) })
	try("ternary", "a", func() { ternary(true, nil) })
	try("ternary", "b", func() { ternary(false, nil) })
	try("loop", "a", func() { loop(one, 1) })
	try("loop", "b", func() { loop(one, 2) })
	for k := range 7 {
		try("many", fmt.Sprint(k), func() { many(k, one) })
	}
}
