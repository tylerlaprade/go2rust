package main

import (
	"fmt"
	"runtime"
)

const (
	size           = 64 << 20
	large          = 300 << 20
	pastEveryStack = 1200 << 20
	part           = 128 << 10

	compared = 64
)

type S struct {
	p *int
	a [size]byte
}

type local struct {
	p *int
	a [size / 5]byte
}

type big struct {
	p *int
	a [large]byte
}

type largest struct {
	p *int
	a [pastEveryStack]byte
}

type P struct {
	p *int
	a [part >> 10][1 << 10]byte
}

type inner struct {
	name string
	rows [3][part >> 13][1 << 10]int64
}

type outer struct {
	inner
	_ int
	s P
	n int
}

type rows [part / 16][2]string

func trace(n int) int { fmt.Println("evaluated", n); return n }

func last(s local) byte { return s.a[len(s.a)-1] }

func kinds(x any) int {
	switch x := x.(type) {
	case P:
		x.a[0][1]++
		return int(x.a[0][1])
	case int:
		return x
	}
	return 0
}

type table [part * 3 / 2]byte

func (t table) sum() (n int) {
	for _, b := range t {
		n += int(b)
	}
	return n
}

func filled(b byte) (t table, ok bool) {
	for i := range t {
		t[i] = b
	}
	return t, true
}

func copies() {
	ones, ok := filled(1)
	twos := ones
	for i, b := range twos {
		twos[len(twos)-1-i] += b
	}
	fmt.Println(ones.sum(), twos.sum(), ok, ones == twos, len(twos))
	ones, twos = twos, ones
	fmt.Println(ones.sum(), twos.sum())
	twos = ones
	twos[3]++
	fmt.Println(ones == twos, twos[3]-ones[3], [part * 3 / 2]byte(twos) == [part * 3 / 2]byte(ones))
	for range 3 {
		var fresh table
		fresh[4]++
		ones[5] += fresh[4]
	}
	i := 0
again:
	var renewed table
	renewed[i]++
	if i++; i < 3 {
		goto again
	}
	fmt.Println(ones[5], renewed.sum())
}

func onlyHeldHere() (n int) {
	var names [part / 8]string
	var numbers [part / 4]*int
	for i := range numbers {
		if i%1000 == 0 {
			names[i/2], numbers[i] = fmt.Sprint(i), &[]int{i}[0]
		}
	}
	for range 3 {
		runtime.GC()
		for i := range 10000 {
			_, _ = fmt.Sprint(i), &[]int{-i}[0]
		}
	}
	held := numbers
	var none [part / 4]*int
	numbers = none
	runtime.GC()
	for _, p := range held {
		if p != nil {
			n += *p
		}
	}
	for _, name := range names {
		n += len(name)
	}
	return n
}

func calls(depth int) int {
	var t table
	t[depth] = 1
	if depth == 0 {
		return t.sum()
	}
	return calls(depth-1) + int(t[depth]) + int(t[depth-1])
}

func recovered(at int) (n int) {
	defer func() {
		if recover() != nil {
			n = at % 7
		}
	}()
	var t table
	t[at]++
	return int(t[at])
}

func generic[T any](x T, depth int) (n int) {
	var all [part]T
	all[depth] = x
	copied := all
	if depth > 0 {
		n = generic(x, depth-1)
	}
	for i, y := range copied {
		if i == compared {
			break
		}
		if any(y) == any(x) {
			n += i + 1
		}
	}
	return n
}

func literal(use bool, p *int) int {
	if use {
		s := &largest{p: p}
		s.a[3] = 1
		return int(s.a[3])
	}
	return 0
}

func elements(n int) int {
	return len(make([][pastEveryStack]byte, n))
}

func variable(use bool, at int) int {
	if use {
		var a [pastEveryStack]byte
		a[at] = 1
		return int(a[at])
	}
	return 0
}

func main() {
	n := 4
	fmt.Println("literal", literal(n != 4, &n))
	fmt.Println("elements", elements(n-4))
	fmt.Println("variable", variable(n != 4, n))
	s := &big{p: &n}
	s.a[len(s.a)-1] = 3
	fmt.Println(*s.p, s.a[len(s.a)-1])
	t := new(S)
	t.p = &n
	t.a[len(t.a)-1] = 5
	fmt.Println(*t.p, t.a[len(t.a)-1])
	o := &outer{n: trace(1), s: P{&n, [part >> 10][1 << 10]byte{7: {3: byte(trace(2))}, {9}}}, inner: inner{rows: [3][part >> 13][1 << 10]int64{1: {5: {6: int64(trace(3))}}}, name: "in"}}
	fmt.Println(o.n, *o.s.p, o.s.a[7][3], o.s.a[8][0], o.rows[1][5][6], o.rows[2][5][6], o.name)
	r := &rows{2: {"x", "y"}, {"z"}}
	fmt.Println(r[2], r[3], r[1] == [2]string{})
	all := []*S{{p: &n}, nil}
	fmt.Println(*all[0].p, all[0].a[1])
	bytes := make([][large]byte, 1)
	bytes[0][5] = 6
	made := make([]S, 2)
	made[1].p = &n
	made[1].a[3] = 7
	fmt.Println(bytes[0][5], bytes[0][6], *made[1].p, made[1].a[3], made[0].p == nil)
	v := S{p: &n}
	w := &v
	w.a[2] = 8
	fmt.Println(*v.p, v.a[2])
	var first, second local
	first.p = &n
	first.a[len(first.a)-1] = 9
	second.a = first.a
	fmt.Println(*first.p, last(first), second.p == nil, second.a[len(second.a)-1], second == first)
	done := make(chan byte)
	go func() {
		var rows [part * 4 * 150]byte
		rows[len(rows)-1] = 10
		done <- rows[len(rows)-1]
	}()
	var kind P
	kind.a[0][1] = 11
	fmt.Println(<-done, kinds(kind), kinds(n))
	copies()
	fmt.Println(onlyHeldHere())
	counts := make(chan int)
	go func() { counts <- calls(1000) }()
	total := <-counts
	for i := range 1000 {
		total += recovered(len(table{}) - 500 + i)
	}
	fmt.Println(total)
	fmt.Println(generic(&n, 30), generic("x", 30), generic(int32(5), 30))
	defer func() { fmt.Println(recover(), n) }()
	var none *int
	_ = &P{p: &n, a: [part >> 10][1 << 10]byte{1: {byte(*none)}}}
}
