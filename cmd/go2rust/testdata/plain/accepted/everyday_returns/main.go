package main

import "fmt"

func early(n int) int {
	x := n * 2
	return x
}

func short(n int) (r int) {
	r = n + 1
	return r
}

func swap(a, b string) (string, string) { return b, a }

func forever() int {
	i := 0
	for {
		i++
		if i > 4 {
			return i
		}
	}
}

func block(n int) int {
	{
		m := n + 1
		return m
	}
}

func labeled(n int) int {
	switch n {
	case 1:
		if n > 0 {
			break
		}
		return 1
	default:
		return 2
	}
	return 3
}

func nothing() {
	fmt.Println("nothing")
	return
}

func parameters(a, b int, c string) int {
	a = a + 1
	return a
}

func rewritten(a int) int {
	a = 5
	return a
}

func choice(n int) string {
	if n == 1 {
		return "one"
	} else if n == 2 {
		n++
		return "two"
	} else {
		return "many"
	}
}

func main() {
	fmt.Println(early(1), short(1), forever(), block(1), labeled(1), labeled(2))
	nothing()
	a, b := swap("x", "y")
	a, c := swap(a, b)
	fmt.Println(a, c, parameters(1, 2, "z"), rewritten(1), choice(2))
	var late int
	if a == "x" {
		late = 1
	} else {
		late = 2
	}
	var never int
	_ = never
	_ = early(3)
	early(4)
	outer := 1
	{
		outer := 2
		outer++
		fmt.Println(outer)
	}
	fmt.Println(late, outer)
}
