package main

import (
	"errors"
	"fmt"
)

// A type declared with its type in parentheses is the type without them.

type pkgPair = [2]string

type pkgTwin (pkgPair)

type count (int)

type names ([]string)

type lookup (map[string]int)

// Types written inside a declared type in parentheses are the types
// without them too. An array's length keeps its parentheses.
type failures [](error)

type Errors = [1](error)

type byKey map[(string)](*int)

type holder struct {
	err  (error)
	vals [(1 + 1) * 2](int)
}

type fn func(int) string

func main() {
	// A goroutine makes every variable a locked one.
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)

	type pair = [2]string
	type twin (pair)
	t := twin{"a", "b"}
	fmt.Println(t[1], t)
	pt := pkgTwin{"c", "d"}
	fmt.Println(pt, len(pt))
	var c count = 3
	n := names{"x"}
	l := lookup{"k": 1}
	fmt.Println(c+1, n, len(n), l, l["k"])
	var a any = pt
	fmt.Println(a)

	f := failures{errors.New("x"), nil}
	fmt.Println(len(f), f[0], f[1] == nil)
	var e Errors
	e[0] = errors.New("y")
	fmt.Println(e[0])
	k := 4
	m := byKey{"a": &k}
	fmt.Println(*m["a"])
	h := holder{err: errors.New("z")}
	h.vals[3] = 7
	fmt.Println(h.err, h.vals, len(h.vals))
	var g fn = func(i int) string { return fmt.Sprint(i * 2) }
	fmt.Println(g(21))
}
