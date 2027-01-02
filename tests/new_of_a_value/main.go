package main

import (
	"fmt"
	"net/url"
)

type point struct{ x, y int }

type named []int

type shape interface{ area() int }

func (p point) area() int { return p.x * p.y }

var (
	count = new(3)
	alias = count
	text  = new("pkg")
	total = new(next() + *count)
)

var calls int

func next() int { calls++; return calls * 10 }

func note(s string) string { fmt.Print(s, " "); return s }

func bump(p *int) int { *p += 100; return *p }

func generic[T any](v T) *T { return new(v) }

func size[T ~[]E, E any](v T) *int { return new(len(v)) }

func try(name string, f func()) {
	defer func() { fmt.Println(name, recover()) }()
	f()
}

func main() {
	fmt.Println(*count, count == alias, *text, *total)
	fmt.Println(*new(123), *new(next()), *new("s"), *new(2.5), *new('a'), *new(1 + 2i))
	i := 4
	b := new(i > 0)
	fmt.Printf("%T %v %T %T %T %T\n", b, *b, new(1), new('a'), new(1.0), new(nil == error(nil)))
	fmt.Printf("%T %T %T\n", new(1<<i), new(uint8(1)<<i), new(i == 4 && i > 2))

	p := point{1, 2}
	q := new(p)
	q.x = 9
	fmt.Println(p, *q, new(p) == new(p))
	a := [3]int{1, 2, 3}
	c := new(a)
	c[0] = 7
	fmt.Println(a, *c, len(c))
	s := new(named{1, 2})
	(*s)[0] = 5
	fmt.Println(*s, *new(map[string]int{"a": 1}))
	var sh shape = p
	fmt.Printf("%T %v\n", new(sh), (*new(sh)).area())
	fmt.Println(*new(shape(point{3, 4})), *new(error(nil)))
	f := new(func() int { return i })
	i = 6
	fmt.Println((*f)())
	fmt.Println(*generic(p), *generic("g"), *generic([2]bool{true}), *size([]int{1, 2}), *generic[any](4))

	x := 1
	fmt.Println(*new(x), bump(&x), *new(x), x)
	y := 1
	pair := []*int{new(y), new(bump(&y)), new(y)}
	fmt.Println(*pair[0], *pair[1], *pair[2])
	fmt.Println(*new(note("a")), note("b"), *new(note("c")))

	var np *point
	arr := []int{1}
	try("nil", func() { fmt.Println(note("before"), new(*np), note("after")) })
	try("index", func() { fmt.Println(note("before"), new(arr[len(calls2())]), note("after")) })
	**new(new(x)) = 3
	fmt.Println(x)
	new(p).x = 4
	_ = new(note("blank"))
	fmt.Println()
	for range 2 {
		z := new(x)
		*z++
		fmt.Print(*z, " ")
	}
	fmt.Println()
	u, err := url.Parse("https://user:pw@example.com/a?b=c#d")
	v := u.Clone()
	v.Host = "other.example"
	fmt.Println(u, v, err, u.User == v.User)
	type T = point
	fmt.Println(*new(T), *new(T{1, 1}), *new(*new(*new(5))))
}

func calls2() []int { return make([]int, 1) }
