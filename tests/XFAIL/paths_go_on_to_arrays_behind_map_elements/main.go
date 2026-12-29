package main

import "fmt"

type grid [2][2]int

type cell struct {
	v int
	a [2]int
}

type rows map[string]*[3]int

type holder struct {
	m  map[string]*[3]int
	g  map[string]*grid
	c  map[string]*[2]cell
	pp map[string]*[2]*[2]int
	mm map[string]map[string]*[2]int
}

type celsius float64

var global = map[int]*[3]int{0: {1, 2, 3}, 7: nil}

func say(name string, i int) int {
	fmt.Println(" ", name)
	return i
}

func key(name string) string {
	fmt.Println("  key", name)
	return name
}

func try(name string, f func()) {
	defer func() { fmt.Println(name, recover()) }()
	f()
}

func swap[K comparable, E any](m map[K]*[2]E, k K, e E) E {
	old := m[k][1]
	m[k][1] = e
	return old
}

func main() {
	h := holder{
		m:  map[string]*[3]int{"a": {1, 2, 3}, "nil": nil},
		g:  map[string]*grid{"a": {{1, 2}, {3, 4}}, "nil": nil},
		c:  map[string]*[2]cell{"a": {{v: 1}, {v: 2}}, "nil": nil},
		pp: map[string]*[2]*[2]int{"a": {{1, 2}, {3, 4}}, "half": {{1, 2}, nil}},
		mm: map[string]map[string]*[2]int{"a": {"b": {5, 6}}},
	}
	i := 1
	fmt.Println(h.m["a"][i], h.g["a"][i][0], h.c["a"][i].v, h.c["a"][i].a[1], h.pp["a"][i][1], h.mm["a"]["b"][i], global[0][i])

	local := map[int]*[3]int{1: {1, 2, 3}}
	local[1][2]++
	named := rows{"a": {4, 5, 6}}
	named["a"][0] -= 10
	named[key("a")][say("i", 1)] = say("value", 50)
	degrees := map[string]*[2]celsius{"a": {1.5, 2.5}}
	degrees["a"][1] /= 2
	bytes := map[[2]int]*[4]byte{{1, 2}: {'a', 'b', 'c', 'd'}}
	bytes[[2]int{1, 2}][3] ^= ' '
	fmt.Println(*local[1], *named["a"], *degrees["a"], string(bytes[[2]int{1, 2}][:]))

	h.m["a"][i] = 20
	h.m["a"][i]++
	h.m["a"][i] /= 2
	h.g["a"][i][0] += 5
	h.g["a"][0] = [2]int{8, 9}
	h.c["a"][i].v--
	h.c["a"][i].a[1] = 9
	h.c["a"][0] = cell{v: 70}
	h.pp["a"][i][1] *= 2
	h.mm["a"]["b"][i] = 60
	global[0][i] = 21
	p := &h.m["a"][2]
	*p = 30
	s := h.m["a"][1:]
	s[0]++
	for j := range h.m["a"] {
		h.m["a"][j]++
	}
	for j, x := range h.m["a"] {
		fmt.Print(j, ":", x, " ")
	}
	fmt.Println(*h.m["a"], *h.g["a"], *h.c["a"], *h.pp["a"][1], *h.mm["a"]["b"], *global[0], len(h.m["a"]), len(h.m["none"]))

	for _, k := range []string{"nil", "none"} {
		try("read "+k, func() { fmt.Println(h.m[key(k)][say("i", 0)]) })
		try("write "+k, func() { h.m[key(k)][say("i", 0)] = say("value", 1) })
		try("add "+k, func() { h.m[key(k)][say("i", 0)] += say("value", 1) })
		try("address "+k, func() { fmt.Println(&h.m[k][0]) })
		try("array in array "+k, func() { h.g[k][0][0]++ })
		try("field "+k, func() { h.c[k][0].v = 1 })
	}
	past := i + 2
	try("read past", func() { fmt.Println(h.m["a"][past]) })
	try("write past", func() { h.m["a"][say("i", past)] = say("value", 1) })
	try("add past", func() { h.m["a"][past]++ })
	try("field past", func() { h.c["a"][i+1].v = 1 })
	try("past in nil", func() { h.m["nil"][past] = 1 })
	try("nil in the array", func() { h.pp["half"][1][0] = 1 })
	try("package variable", func() { global[7][0]++ })
	try("no inner map", func() { h.mm["none"]["b"][0] = 1 })

	numbers := map[string]*[2]int{"k": {7, 8}}
	words := map[int]*[2]string{1: {"a", "b"}}
	fmt.Println(swap(numbers, "k", 3), swap(words, 1, "c"), *numbers["k"], *words[1])
	try("generic", func() { swap(words, 2, "d") })
	h.m["a"][0], h.m["a"][1] = h.m["a"][1], h.m["a"][0]
	fmt.Println((*h.m["a"])[0], h.m["a"][:2])

	h.m["a"][say("i", 0)] = replaced(h.m)
	fmt.Println(*h.m["a"])
}

func replaced(m map[string]*[3]int) int {
	m["a"] = &[3]int{-1, -2, -3}
	return 99
}
