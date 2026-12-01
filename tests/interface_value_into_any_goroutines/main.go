package main

import "fmt"

type I interface{ M() string }

type v struct{ n int }

func (x v) M() string { return fmt.Sprint("v", x.n) }

type p struct{ n int }

func (x *p) M() string { return fmt.Sprint("p", x.n) }

// Wide has I's method without embedding I, so a Wide becomes an I through
// an adapter.
type Wide interface {
	M() string
	W() int
}

func (x v) W() int { return x.n }

func describe(x any) string {
	switch t := x.(type) {
	case v:
		return fmt.Sprint("v ", t.n)
	case *p:
		return fmt.Sprint("*p ", t.n)
	case I:
		return "I " + t.M()
	case nil:
		return "nil"
	}
	return "?"
}

func asI(x any) string {
	if i, ok := x.(I); ok {
		return i.M()
	}
	return "not I"
}

func held() I { return v{7} }

type slot struct{ x any }

func toAny(i I) any { return i }

// A value of one of the program's interfaces put into an interface{}
// holds the interface's dynamic value, not the interface (#523).
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	var i I = v{1}
	var a any = i
	var b any = v{1}
	_, ok := a.(v)
	fmt.Println(ok, a == b, a == a)
	fmt.Println(describe(i), describe(v{2}), asI(i))

	pp := &p{3}
	var j I = pp
	var c any = j
	q, ok := c.(*p)
	q.n = 4
	fmt.Println(ok, pp.n, c == any(pp), describe(j), asI(j), asI(pp))

	var none I
	var d any = none
	fmt.Println(d == nil, describe(none), asI(none))

	var w Wide = v{5}
	var viaW I = w
	fmt.Println(describe(viaW), any(viaW) == any(v{5}))

	xs := []any{i, j, held()}
	fmt.Println(xs...)
	fmt.Printf("%v %T %T\n", xs[2], xs[0], xs[1])
	m := map[string]any{"k": i}
	_, ok = m["k"].(v)
	fmt.Println(ok, describe(held()))

	m["j"] = j
	sl := slot{x: i}
	sl.x = j
	ch := make(chan any, 1)
	ch <- i
	got := <-ch
	fmt.Println(describe(m["j"]), describe(sl.x), describe(got), describe(toAny(j)), toAny(none) == nil)
}
