// A range index, a usize in Rust, and a rune from ranging over a string,
// a char, go into an interface as the int and rune they are in Go, so ==,
// a type switch and %T see their Go types (#482).
package main

import "fmt"

func kind(v any) string {
	switch v.(type) {
	case int:
		return "int"
	case rune:
		return "rune"
	default:
		return fmt.Sprintf("%T", v)
	}
}

func main() {
	var x any
	for i := range []int{5} {
		x = i
	}
	fmt.Println(x == any(0), kind(x))
	for i, r := range "é" {
		fmt.Println(kind(i), kind(r), any(r) == any('é'))
	}
	vals := []any{}
	for i := range []int{7, 8} {
		vals = append(vals, i)
	}
	for i := range []string{"a"} {
		vals = append(vals, i)
	}
	fmt.Println(vals, kind(vals[0]), kind(vals[2]))
	fmt.Printf("%T %v\n", x, x)
}
