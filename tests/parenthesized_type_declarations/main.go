package main

import "fmt"

// A type declared with its type in parentheses is the type without them.

type pkgPair = [2]string

type pkgTwin (pkgPair)

type count (int)

type names ([]string)

type lookup (map[string]int)

func main() {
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
}
