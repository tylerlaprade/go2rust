package main

import (
	"fmt"
)

type In struct {
	a [3]string
	n int
}
type Out struct {
	in   In
	more [2]In
	ok   bool
}

func (o Out) with(s string) Out { o.more[1].a[2] = s; o.in.n++; return o }
func main() {
	var o Out
	q := o.with("z")
	r := q
	r.more[0] = q.more[1]
	r.in.a = q.more[1].a
	fmt.Println(o.more[1].a[2] == "", q.more[1].a[2], r.more[0].a[2], r.in.a[2], q.in.n, r == q, q == o.with("z"), o == Out{})
	l := []Out{o, q}
	for i, x := range l {
		x.in.n += 10
		fmt.Println(i, x.in.n, l[i].in.n, l[i].more[1].a[2])
	}
	for _, a := range r.more {
		for j, s := range a.a {
			fmt.Println(j, s+"|")
		}
	}
}
