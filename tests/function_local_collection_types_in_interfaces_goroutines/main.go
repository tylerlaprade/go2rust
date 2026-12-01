package main

import "fmt"

// A slice, array or map type declared in a function prints, and comes back
// out, when it is held in an interface, as a package-level one does. Its
// name may be another type's too: in another function, or at package level.

type names []bool

func helper() any {
	type names []int
	return names{7, 8}
}

func main() {
	// A goroutine makes every variable a locked one.
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)

	type names []string
	type grid [2]int
	type table map[string]int
	type nested []string
	type value map[int]string
	v := []any{names{"a", "b"}, grid{1, 2}, table{"k": 1}, nested{"x", "y"}, value{1: "one"}, helper(), names(nil)}
	for _, x := range v {
		fmt.Println(x)
		fmt.Printf("%v %T\n", x, x)
	}
	var top any = names{"top"}
	back := top.(names)
	fmt.Println(top, len(back))

	g := grid{3, 4}
	var pg any = &g
	fmt.Println(pg)
	g[0] = 5
	fmt.Println(pg, *pg.(*grid))

	var g1, g2 any = grid{1, 2}, grid{1, 2}
	fmt.Println(g1 == g2, g1 == any(grid{2, 1}))

	switch t := v[2].(type) {
	case table:
		fmt.Println("table", len(t), t["k"])
	case names:
		fmt.Println("names", t)
	}
	n, ok := v[0].(names)
	fmt.Println(n, ok, len(n))
	_, ok = v[5].(names)
	fmt.Println(ok)

	inner := func() any {
		type ids []int
		return ids{9}
	}
	fmt.Println(inner())

	// A type that names another function-local type stays in the
	// function, and still works there, spelled with a local alias too.
	type row struct{ A int }
	type rows []row
	rs := rows{{1}, {2}}
	fmt.Println(len(rs), rs[1].A)
	type base = []int
	type numbers base
	ns := numbers{4, 5}
	fmt.Println(len(ns), ns[1])
}
