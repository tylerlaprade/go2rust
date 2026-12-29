package main

import (
	"errors"
	"fmt"
	"strconv"
)

type Point struct {
	X, Y int
	Tags [3]string
}

type Grid [2][2]Point

type Counter int

func (p Point) Moved(dx int) Point {
	p.X += dx
	p.Tags[1] = "moved"
	return p
}

func (p Point) Sum() int { return p.X + p.Y }

func (p *Point) Reset(x int) {
	p.X = x
	if x > 5 {
		p = &Point{Y: x}
	}
	fmt.Println("reset", p.X, p.Y)
}

func (c Counter) Next() Counter {
	c++
	return c
}

func (g Grid) Marked() Grid {
	g[1][0].Tags[2] = "marked"
	return g
}

func clamp(n, low, high int) int {
	if n < low {
		n = low
	}
	return min(n, high)
}

func results(fail bool) (n int, name string, err error) {
	if fail {
		return 1, "early", errors.New("failed")
	}
	n = 2
	name += "late"
	return
}

func unchanged() (n int, name string) {
	return 3, "returned"
}

func bare() (n int, p Point) { return }

func deferred(fail bool) (n int, note string) {
	defer func() { note += "deferred" }()
	n, note = 4, "set "
	if fail {
		return 5, "returned "
	}
	return
}

func ranged(yield func(int, string) bool) {
	for i := range 3 {
		if !yield(i, strconv.Itoa(i*i)) {
			return
		}
	}
}

func first(limit int) (found string, at int) {
	for i, s := range ranged {
		if i >= limit {
			at = i
			return s, i
		}
		s += "!"
		found = s
	}
	return
}

func generic[T ~int | ~float64, A ~[2]T](v T, a A) (T, A) {
	total := v
	for i := range len(a) {
		total += a[i]
	}
	a[0] = total
	return total, a
}

func jumps(n int) int {
	steps := 0
again:
	half := n / 2
	if n > 1 {
		n = half
		steps++
		goto again
	}
	return steps
}

func main() {
	fixed := 1
	changed := 1
	changed = fixed + 1
	var unset int
	var later int
	later = 7
	counted := 0
	counted++
	added := "a"
	added += "b"
	fmt.Println(fixed, changed, unset, later, counted, added)

	p := Point{X: 1}
	q := p
	q.Y = 5
	r := p
	r.Tags[0] = "tag"
	g := Grid{}
	g[1][1].X = 9
	h := g
	fmt.Println(p, q, r, g, h, p.Moved(3), p, p.Sum(), g.Marked(), g)
	pp := &q
	pp.X = 8
	q.Reset(6)
	fmt.Println(q, *pp, Counter(4).Next())

	a, b := 1, 2
	b, c := 3, a
	a, d := a+b, b
	fmt.Println(a, b, c, d)
	n, err := strconv.Atoi("12")
	m, err := strconv.Atoi("x")
	fmt.Println(n, m, err)
	if v, ok := map[string]int{"k": 1}["k"]; ok {
		v *= 2
		fmt.Println(v, ok)
	}

	var i int
	var s string
	for i = 0; i < 3; i++ {
	}
	for i, s = range []string{"x", "y"} {
	}
	fmt.Println(i, s)
	for k, v := range []int{4, 5} {
		k += v
		fmt.Print(k, " ")
	}
	for i := range 2 {
		i *= 10
		fmt.Print(i, " ")
	}
	for i, s = range ranged {
	}
	fmt.Println(i, s)

	ch := make(chan int, 3)
	ch <- 1
	ch <- 2
	ch <- 3
	var got int
	var open bool
	select {
	case got, open = <-ch:
	}
	select {
	case one := <-ch:
		one++
		fmt.Println(got, open, one)
	}
	got = <-ch
	fmt.Println(got)

	switch v := any(p).(type) {
	case Point:
		v.X = 100
		fmt.Println(v.X, p.X)
	case int:
		fmt.Println(v)
	}
	switch x := fixed; {
	case x == 1:
		x = 2
		fmt.Println(x)
	}

	captured := 1
	shared := 1
	add := func(n int) int {
		n += captured
		shared += n
		return n
	}
	fmt.Println(add(2), add(3), captured, shared)
	(changed) = 9
	(q.Tags)[2] = "z"
	empty := [4]byte{}
	filled := [4]byte{}
	filled[2] = 1
	fmt.Println(changed, q, empty, filled)

	fmt.Println(clamp(-3, 0, 5), clamp(3, 0, 5), clamp(9, 0, 5))
	fmt.Println(results(true))
	fmt.Println(results(false))
	fmt.Println(unchanged())
	fmt.Println(bare())
	fmt.Println(deferred(true))
	fmt.Println(deferred(false))
	fmt.Println(first(1))
	fmt.Println(first(9))
	fmt.Println(generic(1, [2]int{2, 3}))
	fmt.Println(generic(0.5, [2]float64{2, 3}))
	fmt.Println(jumps(100))
}
