package main

import "fmt"

type toggle bool

func (t *toggle) flip() { *t = !*t }

type item struct{ m map[string]int }

func (i *item) hit(n int) {
	if i.m == nil {
		i.m = map[string]int{}
	}
	i.m["a"] += n
}

func (i *item) sum(ns ...int) int {
	for _, n := range ns {
		i.hit(n)
	}
	return i.m["a"]
}

type row [2]toggle

var global [2]toggle
var globalSlice = make([]toggle, 2)
var globalItems [2]item
var globalNumbers [3]int
var globalGrid [2][2]toggle

type holder struct {
	a [2]toggle
	r row
	g [][2]item
}

func (h *holder) run() { h.a[1].flip(); h.r[0].flip(); h.g[0][1].hit(len(h.g)) }

func (r *row) both() { r[0].flip(); r[1].flip() }

func pick(s []toggle) []toggle { return s }

func next(n *int) int { *n++; return *n }

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	global[1].flip()
	globalSlice[1].flip()
	globalItems[1].hit(3)
	globalItems[1].hit(globalItems[1].m["a"])
	globalGrid[1][0].flip()
	fmt.Println(bool(global[1]), bool(globalSlice[1]), globalItems[1].m["a"], bool(globalGrid[1][0]), bool(globalGrid[0][0]))

	h := &holder{g: make([][2]item, 1)}
	h.run()
	fmt.Println(bool(h.a[1]), bool(h.r[0]), h.g[0][1].m["a"])

	var r row
	r.both()
	r[0].flip()
	fmt.Println(bool(r[0]), bool(r[1]))

	rows := make([]row, 2)
	rows[1][0].flip()
	fmt.Println(bool(rows[1][0]), bool(rows[0][0]))

	p := &global
	p[0].flip()
	(*p)[1].flip()
	fmt.Println(bool(global[0]), bool(global[1]))

	pick(globalSlice)[0].flip()
	fmt.Println(bool(globalSlice[0]))

	n := -1
	items := make([]item, 3)
	items[next(&n)].hit(next(&n) + 10)
	fmt.Println(items[0].m["a"], n, items[0].sum(1, items[0].m["a"], 2), items[1].sum())

	for _, line := range globalGrid {
		line[1].flip()
		fmt.Println(bool(line[0]), bool(line[1]))
	}
	fmt.Println(bool(globalGrid[0][1]))
	for i, line := range globalGrid {
		line[i] = true
		line[1].flip()
		fmt.Println(bool(line[0]), bool(line[1]))
	}
	fmt.Println(bool(globalGrid[0][1]), bool(globalGrid[1][1]))
	q := &globalGrid[1]
	q[1].flip()
	fmt.Println(bool(q[1]), bool(globalGrid[1][1]))
	(*q)[0].flip()
	fmt.Println(bool(q[0]), bool(globalGrid[1][0]))
	slot := &globalItems[0]
	slot.hit(2)
	fmt.Println(globalItems[0].m["a"], slot.m["a"])
	numbers := &globalNumbers[1]
	*numbers = 5
	globalNumbers[1]++
	fmt.Println(globalNumbers, *numbers)
	t := &h.a
	t[0].flip()
	fmt.Println(bool(t[0]), bool(h.a[0]))
	m := map[string][]item{"x": make([]item, 1)}
	m["x"][0].hit(4)
	fmt.Println(m["x"][0].m["a"])
}
