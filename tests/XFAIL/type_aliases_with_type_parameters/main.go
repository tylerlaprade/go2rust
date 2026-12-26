package main

import "fmt"

type Vec[T any] = []T

type Pair[A, B any] = struct {
	first  A
	second B
}

type Set[K comparable] = map[K]bool

type Same[T any] = int

type Second[A, B any] = []B

type Node[T any] struct {
	value T
	next  *Node[T]
}

type List[T any] = *Node[T]

type Apply[T, U any] = func(T) U

type Chain[T any] = Vec[Vec[T]]

type Grid[T any] = [2][2]T

type Holder[T any] = interface {
	get() T
	set(T)
}

type Held[T any] struct {
	in Holder[T]
}

type box struct{ in int }

func (b *box) get() int { return b.in }

func (b *box) set(v int) { b.in = v }

type Celsius float64

func (c Celsius) String() string { return fmt.Sprintf("%.1f degrees", float64(c)) }

type Reading[K comparable] = Pair[K, Celsius]

func push[T any](l List[T], v T) List[T] { return &Node[T]{v, l} }

func each[T, U any](v Vec[T], f Apply[T, U]) Vec[U] {
	var out Vec[U]
	for _, x := range v {
		out = append(out, f(x))
	}
	return out
}

func swap[A, B any](p Pair[A, B]) Pair[B, A] { return Pair[B, A]{p.second, p.first} }

func main() {
	v := Vec[int]{1, 2}
	fmt.Println(v, len(v))
	fmt.Println(swap(Pair[string, int]{"a", 1}))
	s := Set[string]{"x": true}
	fmt.Println(s["x"], s["y"])
	var same Same[string] = 7
	fmt.Println(same + 1)
	fmt.Println(Second[int, string]{"b"})
	l := push(push(nil, 1.5), 2.5)
	fmt.Println(l.value, l.next.value, l.next.next == nil)
	fmt.Println(each(v, func(n int) string { return fmt.Sprint(n * 10) }))
	fmt.Println(Chain[int]{{1}, {2, 3}})
	var g Grid[bool]
	g[1][0] = true
	fmt.Println(g)
	fmt.Println(Reading[string]{"noon", 21.5}.second)
	fmt.Printf("%T %T %T\n", v, s, same)
	var h Holder[int] = &box{3}
	h.set(h.get() + 1)
	fmt.Println(h.get(), Held[int]{h}.in.get())
	var plain []int = v
	fmt.Println(plain)
}
