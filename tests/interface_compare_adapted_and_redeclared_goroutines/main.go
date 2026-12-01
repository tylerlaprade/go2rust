package main

import "fmt"

// Inner and Outer have the same method: Outer lists Inner's M again.
type Inner interface{ M() int }

type Outer interface {
	Inner
	M() int
}

// Wide has M without embedding either, so it is adapted to both.
type Wide interface {
	M() int
	N() int
}

type v struct{ n int }

func (x v) M() int { return x.n }
func (x v) N() int { return x.n * 2 }

// Joined embeds two interfaces, and Both has their methods without
// embedding them.
type A interface{ Fa() int }

type B interface{ Fb() int }

type Joined interface {
	A
	B
}

type Both interface {
	Fa() int
	Fb() int
	W() int
}

type j struct{ n int }

func (x j) Fa() int { return x.n }
func (x j) Fb() int { return x.n + 1 }
func (x j) W() int  { return 0 }

type holder struct{ o Outer }

// u holds a slice, so comparing two of its values panics.
type u struct{ s []int }

func (x u) M() int { return len(x.s) }
func (x u) N() int { return 0 }

func compareUncomparable(w Wide) (eq bool, panicked bool) {
	defer func() { panicked = recover() != nil }()
	var a Inner = w
	var b Inner = w
	return a == b, false
}

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	var w Wide = v{1}
	var o Outer = w
	var i Inner = v{1}
	var o2 Outer = v{2}
	fmt.Println(o == i, i == o, o2 == i, i != o2, o.M(), o2.M())

	var both Both = j{1}
	var jw Joined = both
	var jv Joined = j{1}
	var jx Joined = j{2}
	fmt.Println(jw == jv, jv == jw, jw == jx, jw.Fa(), jw.Fb())

	p := &o
	q := &i
	fmt.Println(*p == i, i == *p, *p == *q, *q != o2)
	o = o2
	fmt.Println(*p == i, *p == o2)
	h := holder{o: v{2}}
	r := &h.o
	fmt.Println(*r == o2, i == *r, *r != *p)

	fmt.Println(compareUncomparable(u{}))
}
