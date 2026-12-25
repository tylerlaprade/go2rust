package main

import (
	"errors"
	"fmt"
)

type point struct{ x, y int }

type shower interface{ show() string }

func (p point) show() string { return fmt.Sprint(p.x, "/", p.y) }

var g = 7

func pair(n int) (int, error) {
	if n%2 == 1 {
		return n, errors.New("odd")
	}
	return n * 100, nil
}

func pointers() {
	var ps []*int
	n := 0
again:
	x := n * 10
	ps = append(ps, &x)
	x++
	n++
	if n < 3 {
		goto again
	}
	fmt.Println(*ps[0], *ps[1], *ps[2], ps[0] == ps[1])
}

func closures() {
	var fs []func() int
	n := 0
again:
	count := n
	fs = append(fs, func() int { count++; return count })
	kept := n * 2
	fs = append(fs, func() int { return kept })
	n++
	if n < 3 {
		goto again
	}
	for _, f := range fs {
		fmt.Print(f(), " ", f(), " ")
	}
	fmt.Println()
}

func zeros() {
	n := 0
	var ps []*point
again:
	var i int
	var s []string
	var p point
	var a, b = pair(n)
	var c, d int = n, n + 1
	var e, f, h any
	var sh shower = point{n, i}
	fmt.Println(i, s, p, a, b, c, d, e, f, h, sh.show())
	i, s, p.x, e = n+1, append(s, "a"), n+5, n
	ps = append(ps, &p)
	n++
	if n < 3 {
		goto again
	}
	fmt.Println(*ps[0], *ps[1], *ps[2], i, s, e)
}

func hiding(x int) {
	n := 0
	{
		fmt.Println("outer", x, g)
		x := x + 1
		g := g + x
	again:
		x += g
		y := x
		if n > 0 {
			y := y * 2
		inner:
			x := x + y
			y--
			if y > 40 {
				y := y
				_ = y
				goto inner
			}
			fmt.Println("inner", x, y)
		}
		n++
		if n < 3 {
			goto again
		}
		fmt.Println(x, y, g)
	}
	fmt.Println(x, g)
}

func shadowed() (x int, err error) {
	n := 0
	for i := range 2 {
	retry:
		fmt.Println(x, err, n, i)
		x, err := pair(n)
		p := &x
		n++
		if err != nil {
			*p += 10
			goto retry
		}
		defer func() { fmt.Println("deferred", x, err, *p) }()
	}
	return n, err
}

func deferred() {
	n := 0
again:
	v := point{n, n}
	defer v.show()
	defer func() { fmt.Println("later", v) }()
	v.y = -1
	n++
	if n < 3 {
		goto again
	}
}

func arrays() {
	var all []*[3]int
	n := 0
top:
	arr := [3]int{n}
	sl := arr[:]
	sl[1] = n * n
	all = append(all, &arr)
	const step = 1
	type local struct{ v int }
next:
	l := local{n}
	q := &l
	q.v += step
	n += q.v - n
	if n == 2 {
		n++
		goto next
	}
	if n < 6 {
		goto top
	}
	for _, a := range all {
		fmt.Print(*a, " ")
	}
	fmt.Println(l, n)
}

func redeclared() {
	n := 0
	var errs []*error
	a, err := pair(n)
	errs = append(errs, &err)
again:
	b, err := pair(n + 1)
	errs = append(errs, &err)
	pb := &b
	*pb += a
	n++
	if n < 3 {
		goto again
	}
	fmt.Println(a, b, err, errs[0] == errs[3], *errs[0])
}

func generic[T any](vs ...T) []*T {
	var out []*T
	i := 0
again:
	if i == len(vs) {
		goto done
	}
	{
		v := vs[i]
		out = append(out, &v)
	}
	i++
	goto again
done:
	last := vs[0]
	return append(out, &last)
}

func ranged() {
	n := 0
	var fs []func() int
again:
	sum := 0
	for v := range func(yield func(int) bool) { _ = yield(1) && yield(2) } {
		sum += v + n
	}
	fs = append(fs, func() int { sum++; return sum })
	n++
	if n < 3 {
		goto again
	}
	fmt.Println(fs[0](), fs[1](), fs[2](), fs[0]())
}

func panics(xs []int) {
	defer func() { fmt.Println(recover()) }()
	i := 0
again:
	v := xs[i]
	i++
	fmt.Println(v)
	goto again
}

func main() {
	pointers()
	closures()
	zeros()
	hiding(3)
	fmt.Println(shadowed())
	deferred()
	arrays()
	redeclared()
	for _, p := range generic("a", "b") {
		fmt.Print(*p, " ")
	}
	fmt.Println()
	ranged()
	panics([]int{4, 5})
}
