package main

import "fmt"

type Level int

func (l Level) String() string { return fmt.Sprintf("L%d", int(l)) }

type Weight int64

var current Level = 2
var base = Level(1)

func describe(x any) string { return fmt.Sprintf("%v %T", x, x) }

func main() {
	w := Weight(10)
	fmt.Println(describe(current+0), describe(current), describe(-current))
	fmt.Println(describe(w*3), describe(w+Weight(len("ab"))))
	items := []any{current + base, w - 1}
	for _, it := range items {
		fmt.Printf("%v(%T) ", it, it)
	}
	fmt.Println()
	m := map[string]any{"next": current + 1}
	fmt.Println(m["next"])
}
