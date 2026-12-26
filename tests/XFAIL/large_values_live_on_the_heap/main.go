package main

import "fmt"

const (
	size = 300 << 20
	part = 128 << 10
)

type S struct {
	p *int
	a [size]byte
}

type largest struct {
	p *int
	a [1200 << 20]byte
}

type P struct {
	p *int
	a [part]byte
}

type inner struct {
	name string
	rows [3][part / 8]int64
}

type outer struct {
	inner
	_ int
	s P
	n int
}

type rows [part / 16][2]string

func trace(n int) int { fmt.Println("evaluated", n); return n }

func main() {
	n := 4
	s := &largest{p: &n}
	s.a[len(s.a)-1] = 3
	fmt.Println(*s.p, s.a[len(s.a)-1])
	t := new(S)
	t.p = &n
	t.a[len(t.a)-1] = 5
	fmt.Println(*t.p, t.a[len(t.a)-1])
	o := &outer{n: trace(1), s: P{&n, [part]byte{7: byte(trace(2)), 9}}, inner: inner{rows: [3][part / 8]int64{1: {5: int64(trace(3))}}, name: "in"}}
	fmt.Println(o.n, *o.s.p, o.s.a[7], o.s.a[8], o.rows[1][5], o.rows[2][5], o.name)
	r := &rows{2: {"x", "y"}, {"z"}}
	fmt.Println(r[2], r[3], r[1] == [2]string{})
	all := []*S{{p: &n}, nil}
	fmt.Println(*all[0].p, all[0].a[1])
	bytes := make([][4 * size]byte, 1)
	bytes[0][5] = 6
	made := make([]S, 2)
	made[1].p = &n
	made[1].a[3] = 7
	fmt.Println(bytes[0][5], bytes[0][6], *made[1].p, made[1].a[3], made[0].p == nil)
	v := S{p: &n}
	w := &v
	w.a[2] = 8
	fmt.Println(*v.p, v.a[2])
	defer func() { fmt.Println(recover(), n) }()
	var none *int
	_ = &P{p: &n, a: [part]byte{1: byte(*none)}}
}
