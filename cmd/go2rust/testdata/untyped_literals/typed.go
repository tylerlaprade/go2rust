//go:build !go1.28

package main

import "fmt"

var global names = names{"one": 1}

func origin() point { return point{} }

func both() (*point, []int) { return &point{1, 2}, []int{3} }

func first[T ~[]int](n int) T {
	var v T = T{n, 2}
	return v
}

func declared() {
	var p point = point{1, 2}
	var q *point = &point{x: 3}
	var a [3]int = [3]int{1: 5}
	var none [0]int = [0]int{}
	var l line
	l = line{point{1, 2}, point{y: 4}, &point{5, 6}}
	show("global", global)
	show("var", p)
	show("pointer", *q)
	show("array", a)
	show("empty array", none)
	show("fields", l.from.x+l.to.y+l.tag.y)
	l.to, l.from = point{7, 8}, point{}
	show("assigned", l.to)
	show("assigned", l.from)
	show("returned", origin())
	r, s := both()
	show("returned", *r)
	show("returned", s)
	show("generic", first[path2](4))
}

type path2 []int

func passed() {
	show("arguments", length(point{}, point{1, 2}))
	show("method", path(path{point{1, 1}}).add(point{2, 2}))
	ps := append([]point{}, point{3, 4}, point{})
	show("append", ps)
	show("copy", copy(ps, []point{point{9, 9}}))
	show("copied", ps)
	m := map[point]string{{1, 2}: "a", {3, 4}: "b"}
	show("key", m[point{1, 2}])
	m[point{5, 6}] = "c"
	delete(m, point{1, 2})
	_, ok := m[point{1, 2}]
	show("deleted", ok)
	show("entries", len(m))
	ch := make(chan point, 1)
	ch <- point{7, 7}
	show("sent", <-ch)
	defer func(p point, q *point) { show("deferred", p.x+q.y) }(point{x: 1}, &point{y: 2})
	done := make(chan int)
	go func(p point) { done <- p.y }(point{1, 8})
	show("goroutine", <-done)
}

func compared() {
	p := point{1, 2}
	same, other := p == point{1, 2}, point{2, 1} == p
	fmt.Println(same, other, [2]int{1, 2} == [2]int{1, 2})
	switch p {
	case point{}:
		fmt.Println("zero")
	case point{1, 2}:
		fmt.Println("one, two")
	}
}

func inOrder() {
	var m *names
	x := 1
	bump := func() int { x++; return x }
	var held names = names{"x": x, "bumped": bump(), "after": x}
	show("map", held)
	n := names{}
	m = &n
	show("empty", len(*m))
	show("sum", sum(point{step("a", 1), step("b", 2)}, &point{y: step("c", 3)}, step("d", 4)))
}

func sum(p point, q *point, n int) int { return p.x + p.y + q.x + q.y + n }

func indexed(p *point) {
	show("never", sum(point{step("e", 1), p.x}, &point{step("f", 1), 2}, step("g", 1)))
}
