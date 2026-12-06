// In a program with goroutines: x, y = y, x swaps two slices, two func values, two fields or two
// elements of them; a nil slice moves like any other, and a three-way
// rotation a, b, c = c, a, b gives each its neighbor's value.
package main

import (
	"fmt"
	"sync"
)

type nat []int

func (z nat) grow(n int) nat {
	for len(z) < n {
		z = append(z, 7)
	}
	return z
}

type S struct {
	a, b []int
	n, m nat
	f, g func() int
}

func main() {
	x, y := []int{1}, []int{2, 3}
	x, y = y, x
	fmt.Println(x, y)
	var a, b nat
	b, a = a.grow(2), b
	fmt.Println(a, b, a == nil)
	c, d := nat{1}, nat{2, 2}
	c, d = d, c
	fmt.Println(c, d)
	var e, f nat
	e, f = f, nat{5}
	fmt.Println(e, f, e == nil)

	s := S{a: []int{1}, b: []int{2, 2}, n: nat{3}, m: nat{4, 4}}
	s.a, s.b = s.b, s.a
	s.n, s.m = s.m, s.n
	fmt.Println(s.a, s.b, s.n, s.m)
	one, two := func() int { return 1 }, func() int { return 2 }
	one, two = two, one
	fmt.Println(one(), two())
	s.f, s.g = one, two
	s.f, s.g = s.g, s.f
	fmt.Println(s.f(), s.g())
	xs := [][]int{{1}, {2}}
	xs[0], xs[1] = xs[1], xs[0]
	fmt.Println(xs)
	p := &S{a: []int{5}}
	p.a, p.b = p.b, p.a
	fmt.Println(p.a == nil, p.b)
	r1, r2, r3 := []string{"a"}, []string{"b"}, []string{"c"}
	r1, r2, r3 = r3, r1, r2
	fmt.Println(r1, r2, r3)

	// A goroutine swaps the slices main holds.
	var wg sync.WaitGroup
	wg.Add(1)
	go func() {
		defer wg.Done()
		r1, r3 = r3, r1
	}()
	wg.Wait()
	fmt.Println(r1, r3)
}
