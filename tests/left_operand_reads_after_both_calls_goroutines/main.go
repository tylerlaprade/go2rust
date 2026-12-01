package main

import "fmt"

// gc runs every call of a binary expression, left to right, before it
// reads the variables, elements and fields beside them. In m[idx()] + drop()
// it calls idx, then drop, and only then looks m up, so the lookup sees what
// drop did. The specification leaves this order open; these cases pin gc's.

type pt struct{ x, y int }

type holder struct{ items []int }

func (h *holder) pick() int { return 1 }

var g = []int{4, 5}

func main() {
	// A goroutine makes every variable a locked one.
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)

	m := map[int]int{0: 1}
	idx := func() int { return 0 }
	drop := func() int { delete(m, 0); return 5 }
	fmt.Println(m[idx()] + drop())

	s := []int{1, 2}
	set := func() int { s[0] = 9; return 0 }
	fmt.Println(s[idx()] + set())

	// s[0] is read after both calls.
	fmt.Println(s[0] + set() + func() int { s[0] = 7; return 0 }())

	p := &pt{1, 2}
	get := func() *pt { return p }
	move := func() int { p.x = 40; return 2 }
	fmt.Println(get().x + move())

	t := []string{"a", "b"}
	name := func() int { return 1 }
	rename := func() string { t[1] = "z"; return "!" }
	fmt.Println(t[name()] + rename())

	fmt.Println(g[idx()] < func() int { g[0] = 1; return 3 }())

	h := &holder{items: []int{1, 2}}
	other := func() int { h.items[1] = 20; return 1 }
	fmt.Println(h.items[h.pick()] + other())

	counts := map[string]int{"a": 1}
	forget := func() int { delete(counts, "a"); return 0 }
	key := func() string { return "a" }
	if counts[key()] > forget() {
		fmt.Println("kept")
	} else {
		fmt.Println("forgotten")
	}

	words := []string{"x", "y"}
	mark := func() string { words[0] = "w"; return "!" }
	total := words[idx()] + mark()
	total += words[idx()] + mark()
	fmt.Println(total)

	// == between values that are not numbers, strings or booleans.
	vals := map[string]any{"k": 1}
	slot := func() string { return "k" }
	swap := func() any { vals["k"] = 2; return 2 }
	fmt.Println(vals[slot()] == swap())
	vals["k"] = 1
	fmt.Println(vals["k"] == swap())

	ptrs := []*pt{{1, 2}, {3, 4}}
	first := ptrs[0]
	replace := func() *pt { ptrs[0] = &pt{5, 6}; return first }
	fmt.Println(ptrs[idx()] == replace())

	pts := []pt{{1, 2}}
	remake := func() pt { pts[0] = pt{7, 8}; return pt{7, 8} }
	fmt.Println(pts[idx()] == remake(), pts[idx()] != remake())

	errs := []error{fmt.Errorf("a")}
	wipe := func() error { errs[0] = nil; return nil }
	fmt.Println(errs[idx()] == wipe())

	// A left operand that is one call is evaluated whole, before the right.
	read := func(v int) int { return v }
	fmt.Println(read(s[0]) + set())
}
