package main

import "fmt"

// A type switch's binding takes a name Rust reserves, as fn, match and
// type, or the name of a package-level variable, which a local binding
// beside it is renamed from.

type Builtin func(int) int

type Lambda struct{ params []string }

var total = 100

func describe(v any) string {
	switch fn := v.(type) {
	case Builtin:
		return fmt.Sprint("builtin ", fn(20))
	case *Lambda:
		return fmt.Sprint("lambda/", len(fn.params))
	case nil:
		return "nil"
	default:
		return fmt.Sprintf("other %v", fn)
	}
}

func kind(v any) string {
	switch match := v.(type) {
	case int:
		return fmt.Sprint("int ", match+1)
	case string:
		return "string " + match
	}
	switch total := v.(type) {
	case float64:
		return fmt.Sprint("float ", total*2)
	}
	return "unknown"
}

func main() {
	fmt.Println(describe(Builtin(func(x int) int { return x + 1 })))
	fmt.Println(describe(&Lambda{[]string{"a", "b"}}))
	fmt.Println(describe(nil), describe(3))
	fmt.Println(kind(4), kind("s"), kind(1.5), kind(true), total)
	for _, v := range []any{1, "x"} {
		switch type_ := v.(type) {
		case int:
			fmt.Println("i", type_)
		default:
			fmt.Println("d", type_)
		}
	}
}
