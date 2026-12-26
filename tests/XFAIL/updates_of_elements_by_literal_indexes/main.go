package main

import (
	"fmt"
	"strings"
)

type Box struct {
	arr  [3]int
	word [2]string
	by   [2]uint
	real [2]float64
}

func ints(v ...int) []int { return v }

func try(name string, f func()) {
	defer func() {
		if r := recover(); r != nil {
			fmt.Printf("%s: %v\n", name, r)
		}
	}()
	f()
}

func slices(s []int, b *Box, i, at int) {
	s[i] += b.arr[[]int{at}[0]]
	fmt.Println("add", s)
	s[i] -= b.arr[[]int{0, at}[1]] + 1
	fmt.Println("sub", s)
	s[i] /= b.arr[[]int{at}[0]] - 3
	fmt.Println("div", s)
	s[i] &^= b.arr[ints(at)[0]] | 1
	fmt.Println("clear", s)
}

func maps(m map[string]int, b *Box, key string, at int) {
	m[key] += b.arr[[]int{at}[0]]
	fmt.Println("add", m)
	m[key] /= b.arr[[]int{at}[0]] - 3
	fmt.Println("div", m)
	m[key] %= b.arr[[]int{at}[0]]
	fmt.Println("rem", m)
}

func keyed(m map[any]int, b *Box, key any, at int) {
	m[key] /= b.arr[[]int{at}[0]] - 3
	fmt.Println("keyed", len(m), m[key])
}

func words(s []string, b *Box, i, at int) {
	s[i] += b.word[[]int{at}[0]]
	fmt.Println("words", strings.Join(s, ","))
}

func shifts(s []int32, b *Box, i, at int) {
	s[i] <<= b.by[[]int{at}[0]]
	s[i] >>= b.by[[]int{at}[0]] - 1
	fmt.Println("shifts", s)
}

func reals(s []float64, b *Box, i, at int) {
	s[i] *= b.real[[]int{at}[0]] + 1
	fmt.Println("reals", s)
}

func fields(b, c *Box, at int) {
	b.arr[at] += c.arr[[]int{at}[0]]
	fmt.Println("fields", b.arr)
}

type Celsius float64

func generic[T ~int | ~float64](s []T, b *struct{ arr [2]T }, i, at int) {
	s[i] += b.arr[[]int{at}[0]]
	fmt.Println("generic", s)
}

func main() {
	box := func() *Box {
		return &Box{[3]int{3, 4, 5}, [2]string{"x", "y"}, [2]uint{2, 3}, [2]float64{0.5, 1.5}}
	}
	for _, b := range []*Box{box(), nil} {
		for _, i := range []int{1, 7} {
			for _, at := range []int{0, 1, 9} {
				name := fmt.Sprint(b != nil, i, at)
				try("slices "+name, func() { slices([]int{10, 20}, b, i, at) })
				try("words "+name, func() { words([]string{"a", "b"}, b, i, at) })
				try("shifts "+name, func() { shifts([]int32{1, 1 << 30}, b, i, at) })
				try("reals "+name, func() { reals([]float64{1, 2}, b, i, at) })
			}
		}
		for _, at := range []int{0, 1, 9} {
			name := fmt.Sprint(b != nil, at)
			m := map[string]int{"a": 10}
			try("maps "+name, func() { maps(m, b, "a", at) })
			try("new "+name, func() { maps(m, b, "b", at) })
			fmt.Println(m)
			try("nil map "+name, func() { maps(nil, b, "a", at) })
			k := map[any]int{1: 10}
			try("keyed "+name, func() { keyed(k, b, 1, at) })
			try("unhashable "+name, func() { keyed(k, b, []int{1}, at) })
			fmt.Println(len(k))
			try("fields "+name, func() { fields(box(), b, at) })
			try("nil fields "+name, func() { fields(b, box(), at) })
		}
	}
	try("generic", func() { generic([]Celsius{1, 2}, &struct{ arr [2]Celsius }{[2]Celsius{3, 4}}, 1, 1) })
	try("generic nil", func() { generic([]int{1}, nil, 3, 1) })
}
