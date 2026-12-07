package main

import (
	"fmt"
	"os"
	"strings"
)

type Name string

func pick(i int) any {
	if i == 0 {
		return "s"
	}
	return i
}

func main() {
	var v any = []any{"a", 2}
	xs := []any{"b", 3}
	m := map[string]any{"k": "c", "n": 7}
	fmt.Println(fmt.Sprint(v.([]any)[0], 4), fmt.Sprint(xs[0], 5), fmt.Sprint(m["k"], 6), fmt.Sprint(m["n"], 6))
	fmt.Println(fmt.Sprint(pick(0), pick(1), pick(2)), fmt.Sprint(xs[1], xs[1]), fmt.Sprint(m["missing"], 1))
	var b strings.Builder
	fmt.Fprint(&b, xs[0], 1, xs[1], 2)
	fmt.Println(b.String())
	fmt.Print(m["k"], 8, "\n")
	fmt.Fprint(os.Stdout, pick(3), pick(0), "\n")
}
