package main

import "fmt"

type counter struct{ seen int }

func (c counter) with(names ...string) int {
	return c.seen + len(names)
}

func shown(n int) int {
	fmt.Println("shown", n)
	return n
}

func sum(first int, rest ...int) int {
	for i, n := range rest {
		fmt.Println("item", i, n)
		first += n
	}
	return first
}

func join(mark string, parts ...string) string {
	text := ""
	for i, part := range parts {
		if i > 0 {
			text += mark
		}
		text += part
	}
	return text
}

func all(parts ...string) string {
	return "(" + join("-", parts...) + ")"
}

func main() {
	fmt.Println(sum(1), sum(1, 2), sum(1, 2, 3, 4))
	fmt.Println(sum(shown(1), shown(2), shown(3)))
	list := []int{7, 8}
	fmt.Println(sum(5, list...), len(list))
	word := "b"
	fmt.Println(join("+"), join("+", word), join("+", "a", word, word+"c"), word)
	fmt.Println(all(), all("x"), all("x", "y"))
	c := counter{seen: 4}
	fmt.Println(c.with(), c.with("a", word), word)
}
