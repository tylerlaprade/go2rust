package main

import (
	"fmt"
	"time"
	"unsafe"
)

type Point struct{ X, Y int }

type Counter struct{ n int }

func (c Counter) zero() bool { return c.n == 0 }

type Gauge struct{ level float64 }

func (g *Gauge) zero() { g.level = 0 }

func (g *Gauge) nil() bool { return g == nil }

type Holder struct{ Gauge }

type Level int

func (l Level) zero() Level { return l - l }

type Zeroer interface{ zero() bool }

type Box[T any] struct {
	Value T
	Next  *Box[T]
}

type Names []string

type Handler func(int) string

func zeroOf[T any]() T {
	var v T
	return v
}

func orZero[T comparable](v T, keep bool) (result T) {
	if keep {
		return v
	}
	return
}

func reset[T Zeroer](v T) (T, bool) {
	var fresh T
	return fresh, v.zero()
}

func pick[T any](a, b T) T { return b }

func main() {
	var (
		p  Point
		c  Counter
		g  Gauge
		h  Holder
		l  Level
		b  Box[string]
		n  Names
		f  Handler
		e  error
		z  Zeroer
		s  struct{ A, B int }
		u  unsafe.Pointer
		w  uintptr
		x  complex128
		d  time.Duration
		t  time.Time
		a  [3]Point
		ch chan int
		r  <-chan int
		ok bool
		st string
	)
	fmt.Println(p, c, c.zero(), g, h, l, l.zero(), b, n == nil, f == nil, e, z == nil, s, u, w, x, d, t.IsZero(), a, ch == nil, r == nil, ok, st == "")
	g.level = 2
	g.zero()
	h.level = 3
	h.zero()
	var none *Gauge
	fmt.Println(g, h, none.nil(), (&g).nil())
	fmt.Println(zeroOf[Point](), zeroOf[*Point](), zeroOf[Counter](), zeroOf[[]int]() == nil, zeroOf[map[string]int](), zeroOf[Box[int]](), zeroOf[error](), zeroOf[[2]string](), zeroOf[Level]())
	fmt.Println(orZero(p, true), orZero(Counter{4}, false), orZero("text", false) == "", orZero(Level(3), false))
	fresh, was := reset(Counter{5})
	fmt.Println(fresh, was)
	fmt.Println(pick(&p, nil) == nil, pick([]int{1}, nil) == nil, pick(map[int]int{}, nil) == nil, pick(ch, nil) == nil, pick(func() {}, nil) == nil, pick(e, nil) == nil, pick(any(1), nil) == nil)
	pointers := []*Point{nil, {1, 2}, nil}
	lists := [][]int{nil, {1}, nil}
	tables := map[string]map[string]int{"a": nil, "b": {"c": 1}}
	calls := []func() int{nil, func() int { return 7 }}
	errs := [...]error{nil, e}
	boxes := []Box[int]{{}, {Value: 2, Next: nil}}
	fmt.Println(pointers[0] == nil, *pointers[1], lists[0] == nil, len(lists), tables["a"] == nil, tables, calls[0] == nil, calls[1](), errs, boxes)
	made := new(Box[Point])
	made.Value.X = 3
	*made = Box[Point]{}
	fmt.Println(*made, new(Counter).zero(), *new(Level))
	*pointers[1] = Point{}
	fmt.Println(*pointers[1])
}
