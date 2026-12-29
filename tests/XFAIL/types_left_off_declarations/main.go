package main

import (
	"errors"
	"fmt"
	"strconv"
)

type Celsius float64

type Point struct{ X, Y int }

type Pair[A, B any] struct {
	First  A
	Second B
}

type Failure struct{ code int }

func (f *Failure) Error() string { return "failure " + strconv.Itoa(f.code) }

const Limit = 40

const Small int8 = 3

func double(n int) int { return n * 2 }

func fail(code int) *Failure { return &Failure{code} }

func both() (int8, string) { return 7, "both" }

func keep[T any](v T) T { return v }

func none[T any]() (v T) { return }

func show(vs ...any) {
	for _, v := range vs {
		fmt.Printf("%T=%v ", v, v)
	}
	fmt.Println()
}

func main() {
	n := 3
	a, b := 1, 2.5
	big := 1 << n
	var wide uint64 = 1 << n
	narrow := uint8(200)
	sum := narrow + 100
	r := 'x'
	c := byte('y')
	limit := Limit
	small := Small
	total := 60 * 60
	third := 1 / 3.0
	degrees := Celsius(20)
	warmer := degrees + 1.5
	yes := true
	no := n == 4
	show(n, a, b, big, wide, narrow, sum, r, c, limit, small, total, third, degrees, warmer, yes, no)

	x, y := n+1, small-1
	least, most := min(2, n), max(small, 1)
	shifted := small << 2
	part := 1 + float32(n)
	mixed := 2i * complex(1, float64(n))
	show(x, y, least, most, shifted, part, mixed, -small, ^narrow)

	p := Point{1, 2}
	q := &Point{X: 3}
	pair := Pair[int8, any]{1, nil}
	pairs := &Pair[string, []int]{Second: []int{1}}
	inner := pair.First
	held := pairs.Second
	show(p, *q, pair, *pairs, inner, held)

	list := []int8{1, 2, 3}
	empty := []string{}
	table := map[string]uint16{"a": 1}
	made := make([]Point, 2)
	array := [...]float32{1, 2}
	first, middle, value := list[0], list[1:2], table["a"]
	got, found := table["b"]
	list = append(list, 4)
	longer := append(empty, "z")
	show(list, empty, table, made, array, first, middle, value, got, found, longer, len(list))

	twice := double
	add := func(a, b int8) int8 { return a + b }
	again := add
	var printer func(int) string = strconv.Itoa
	method := q.sum
	expression := (*Point).sum
	fmt.Println(twice(4), add(1, 2), again(3, 4), printer(5), method(), expression(q))

	var err error = fail(3)
	other := errors.New("other")
	var target *Failure
	matched := errors.As(err, &target)
	number, bad := strconv.Atoi("x1")
	small8, word := both()
	show(err, other, target.code, matched, number, bad, small8, word)

	var held2 any = 5
	var box any = keep(small)
	k, f := keep(9), keep[float32](2)
	z := none[*Point]()
	as, ok := held2.(int)
	st, isString := held2.(fmt.Stringer)
	sure := held2.(int)
	show(held2, box, k, f, z == nil, as, ok, st, isString, sure)

	ch := make(chan int16, 2)
	ch <- 5
	var send chan<- int16 = ch
	received := <-ch
	send <- 6
	late, open := <-ch
	show(received, late, open)

	var count int
	var later Point
	var grid [2][2]int8
	counter := func() int { count++; later.X += count; grid[1][0]++; return count }
	one := counter()
	two, three := counter(), counter()
	show(one, two, three, count, later, grid)
	switch v := box.(type) {
	case int8:
		w := v + 1
		show(w)
	case error, string:
		show(v)
	}
	n, m := 10, n
	show(n, m)
	pointed()
	pointedVars()
	plainVars()
	pointedAlone()
}

func (p *Point) sum() int { return p.X + p.Y }

func pointed() {
	n, s, f, r, y, z, c, t, l, m, k, a, e, p, g, i, q, u := 4, "x", 2.5, 'r', 1<<3, 2i, Celsius(3), Small, []int{}, map[string]int{"k": 1}, make([]int8, 1), [...]int{1, 2}, error(nil), (*Point)(nil), none[int](), any(7), Pair[int, string]{1, "b"}, double
	pointers := []any{&n, &s, &f, &r, &y, &z, &c, &t, &l, &m, &k, &a, &e, &p, &g, &i, &q}
	for _, v := range pointers {
		fmt.Printf("%T ", v)
	}
	bump := func() int { n++; u = nil; return n }
	fmt.Println(bump(), u == nil)
	show(n, s, f, r, y, z, c, t, l, m, k, a, e, p, g, i, q, len(l), len(k), a[1]+n)
}

func pointedVars() {
	var n, s, f, r, y, z, c, t, l, m, k, a, e, p, g, i, q, u = 4, "x", 2.5, 'r', 1 << 3, 2i, Celsius(3), Small, []int{}, map[string]int{"k": 1}, make([]int8, 1), [...]int{1, 2}, error(nil), (*Point)(nil), none[int](), any(7), Pair[int, string]{1, "b"}, double
	pointers := []any{&n, &s, &f, &r, &y, &z, &c, &t, &l, &m, &k, &a, &e, &p, &g, &i, &q}
	for _, v := range pointers {
		fmt.Printf("%T ", v)
	}
	bump := func() int { n++; u = nil; return n }
	fmt.Println(bump(), u == nil)
	show(n, s, f, r, y, z, c, t, l, m, k, a, e, p, g, i, q, len(l), len(k), a[1]+n)
}

func plainVars() {
	var n, s, f, r, y, z, c, t, l, m, k, a, e, p, g, i, q, u = 4, "x", 2.5, 'r', 1 << 3, 2i, Celsius(3), Small, []int{}, map[string]int{"k": 1}, make([]int8, 1), [...]int{1, 2}, error(nil), (*Point)(nil), none[int](), any(7), Pair[int, string]{1, "b"}, double
	fmt.Println(u(2))
	show(n, s, f, r, y, z, c, t, l, m, k, a, e, p, g, i, q, len(l), len(k), a[1]+n)
}

func pointedAlone() {
	n := 4
	s := "x"
	f := 2.5
	r := 'r'
	y := 1 << 3
	z := 2i
	c := Celsius(3)
	t := Small
	l := []int{}
	m := map[string]int{"k": 1}
	k := make([]int8, 1)
	a := [...]int{1, 2}
	e := error(nil)
	p := (*Point)(nil)
	g := none[int]()
	i := any(7)
	q := Pair[int, string]{1, "b"}
	u := double
	pointers := []any{&n, &s, &f, &r, &y, &z, &c, &t, &l, &m, &k, &a, &e, &p, &g, &i, &q}
	for _, v := range pointers {
		fmt.Printf("%T ", v)
	}
	bump := func() int { n++; u = nil; return n }
	fmt.Println(bump(), u == nil)
	show(n, s, f, r, y, z, c, t, l, m, k, a, e, p, g, i, q, len(l), len(k), a[1]+n)
}
