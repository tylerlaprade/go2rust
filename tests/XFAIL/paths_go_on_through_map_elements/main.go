package main

import "fmt"

type item struct {
	name string
	n    int
	list [3]int
	next *item
}

type items map[string]*item
type names []string
type grid [3]int
type word string
type row *[3]int

type shop struct {
	stock items
	named names
	cells grid
}

var stock = items{"a": {name: "global a"}}
var order = names{"x", "y"}

func try(name string, f func()) {
	defer func() { fmt.Println(name, recover()) }()
	f()
}

type key struct{ v any }

func main() {
	m := items{"a": {name: "a", n: 1}, "b": {name: "b", next: &item{name: "b.next"}}}
	plain := map[string]*item{"a": m["a"]}
	fmt.Println(m["a"].name, m["b"].next.name, plain["a"].n)
	m["a"].n = 7
	m["a"].n += 2
	m["a"].n++
	m["b"].next.list[1] = 4
	p := &m["a"].n
	*p *= 3
	fmt.Println(plain["a"].n, m["b"].next.list, m["a"].list[2])

	try("missing", func() { fmt.Println(m["none"].name) })
	try("missing set", func() { m["none"].n = 1 })
	try("missing add", func() { m["none"].n++ })
	try("missing next", func() { fmt.Println(m["a"].next.name) })
	var none items
	try("nil map", func() { fmt.Println(none["a"].n) })
	try("bad key", func() {
		keyed := map[any]*item{}
		fmt.Println(keyed[key{[]int{1}}].n)
	})

	replace := func() int {
		m["a"] = &item{name: "replaced"}
		return 5
	}
	old := m["a"]
	m["a"].n = replace()
	fmt.Println(old.n, m["a"].n, m["a"].name)
	old = m["a"]
	index := func() int {
		m["a"] = &item{name: "again", list: [3]int{0, 9, 0}}
		return 1
	}
	fmt.Println(m["a"].list[index()], old.list, m["a"].name)
	fmt.Println(m["a"].n, replace(), m["a"].n)

	s := names{"one", "two"}
	alias := s
	s[1] = "deux"
	g := grid{1, 2, 3}
	copied := g
	g[2] = 30
	w := word("text")
	r := row(&[3]int{4, 5, 6})
	r[1] = 50
	fmt.Println(alias[1], s[0], g[2], copied[2], w[1], r[1])
	try("past the end", func() { fmt.Println(s[len(alias)]) })
	order[1] = "why"
	stock["a"].n = 3
	fmt.Println(order[1], stock["a"].name, stock["a"].n)

	held := &shop{stock: m, named: s, cells: g}
	held.stock["b"].next.n = 11
	held.named[0] += "!"
	held.cells[1]++
	pn, pg := &held.named, &held.cells
	(*pn)[1] = "zwei"
	pg[0] = 8
	fmt.Println(held.stock["b"].next.n, s, held.cells, m["b"].next.n)
	var nilNames *names
	try("nil named", func() { fmt.Println((*nilNames)[0]) })
	var nilGrid *grid
	try("nil grid", func() { nilGrid[1] = 2 })
	func() { g[0], s[0] = 100, "captured" }()
	fmt.Println(g, s)
}
