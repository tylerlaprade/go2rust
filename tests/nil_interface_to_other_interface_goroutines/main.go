package main

import "fmt"

// A nil value of one interface converted to another interface is nil: in a
// declaration, an assignment, an argument, a return, a package variable and
// the elements of a composite literal. A non-nil one keeps its dynamic value.
// The same program with a goroutine, so every value is behind a lock.

type R interface{ R() string }

type RW interface {
	R() string
	W()
}

type T struct{ n int }

func (t *T) R() string { return fmt.Sprint("r", t.n) }
func (t *T) W()        { t.n++ }

var gr R
var grw RW

func isNil(r R) bool         { return r == nil }
func asR(rw RW) R            { return rw }
func asRPair(rw RW) (R, int) { return rw, 1 }
func asAny(rw RW) any        { return rw }

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	var rw RW
	var r R = rw
	fmt.Println(r == nil)
	r = rw
	fmt.Println(r == nil, isNil(rw), asR(rw) == nil, asAny(rw) == nil)
	x, _ := asRPair(rw)
	fmt.Println(x == nil)
	gr = grw
	fmt.Println(gr == nil)
	rs := []R{rw}
	m := map[string]R{"a": rw}
	s := struct{ r R }{rw}
	fmt.Println(rs[0] == nil, m["a"] == nil, s.r == nil)

	rw = &T{1}
	r = rw
	rw.W()
	fmt.Println(r.R(), isNil(rw), asR(rw).R())
	t, ok := r.(*T)
	fmt.Println(t.n, ok)
	back, ok := r.(RW)
	back.W()
	fmt.Println(r.R(), ok, back == rw)
	var e any = r
	_, ok = e.(*T)
	fmt.Println(ok)
}
