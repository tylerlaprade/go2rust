package main

import "fmt"

func next(n int) int {
	fmt.Println("next", n)
	return n + 1
}

func word(n int) string {
	fmt.Println("word", n)
	if n == 0 {
		return ""
	}
	if n == 1 {
		return "one"
	}
	return "many"
}

func list(n int) []string {
	fmt.Println("list", n)
	all := []string{"a"}
	for range n {
		all = append(all, "b")
	}
	return all
}

func odd(n int) bool {
	fmt.Println("odd", n)
	return n%2 == 1
}

func numbers(n int) {
	switch next(n) {
	case 1:
		fmt.Println("first")
		fallthrough
	case 2:
		fmt.Println("second")
	case 3:
		fmt.Println("third")
	default:
		fmt.Println("later")
	}
	switch next(n) {
	case n, 2:
		fmt.Println("two")
	case next(2):
		fmt.Println("three")
		fallthrough
	default:
		fmt.Println("other")
	}
	switch next(n) + next(n+1) {
	case 3:
		fmt.Println("three")
		fallthrough
	case n * 3:
		fmt.Println("three times")
	case 5:
		fmt.Println("five")
	}
	switch next(n) {
	default:
		fmt.Println("neither")
	case 2:
		fmt.Println("two")
		fallthrough
	case 4:
		fmt.Println("four")
	}
}

func texts(n int) {
	switch word(n) {
	case "":
		fmt.Println("empty")
		fallthrough
	case "one", word(1):
		fmt.Println("one")
	default:
		fmt.Println("more")
	}
	switch word(n) + "!" {
	case "!", "one!":
		fmt.Println("short")
		fallthrough
	case word(2) + "!":
		fmt.Println("long")
	}
	switch text := word(n); word(n + 1) {
	case text:
		fmt.Println("same", text)
	case "one":
		fmt.Println("one after", text)
		fallthrough
	default:
		fmt.Println("done")
	}
}

func others(n int) {
	switch len(list(n)) {
	case n:
		fmt.Println("never")
	case 1:
		fmt.Println("one")
		fallthrough
	case next(1):
		fmt.Println("two")
	case len(list(2)):
		fmt.Println("three")
	}
	switch list(n)[0] {
	case "b":
		fmt.Println("b")
	case "a":
		fmt.Println("a")
		fallthrough
	default:
		fmt.Println("end")
	}
	switch odd(n) {
	case n > 2:
		fmt.Println("alike")
		fallthrough
	case n == 1:
		fmt.Println("one")
	default:
		fmt.Println("unlike")
	}
}

func main() {
	for n := range 4 {
		numbers(n)
		texts(n)
		others(n)
	}
}
