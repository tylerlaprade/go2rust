package main

import "fmt"

var trace []string

func note(s string, n int) int {
	trace = append(trace, s)
	return n
}

func count(n int) int {
	total := 0
outer:
inner:
	for i := 0; i < 3; i++ {
		if i == 2 {
			break inner
		}
		total += n
	}
	n--
	if n > 3 {
		goto outer
	}
	if n > 0 {
		goto inner
	}
	return total
}

func three(n int) (path string) {
a:
b:
c:
	n = note("step", n) - 1
	switch n {
	case 3:
		path += "a"
		goto a
	case 2:
		path += "b"
		goto b
	case 1:
		path += "c"
		goto c
	}
	return path
}

func inClause(n int) int {
	switch {
	case n > 0:
	x:
	y:
		type step struct{ By int }
		n -= step{2}.By
		if n > 4 {
			goto x
		}
		if n > 0 {
			goto y
		}
	}
	return n
}

func main() {
	fmt.Println(count(5))
	fmt.Println(three(4), len(trace))
	fmt.Println(inClause(9))
}
