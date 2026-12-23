// An element written {...} in a literal of a defined pointer type, or of
// a type parameter whose core type is a pointer, is &T{...} of that type
// (Go's test/typeparam/issue50833.go).
package main

import "fmt"

type (
	S  struct{ f int }
	PS *S
)

func b() []PS { return []PS{{f: 1}, {f: 2}} }

func c[P *S]() []P { return []P{{f: 3}} }

func main() {
	for _, p := range b() {
		fmt.Print(p.f, " ")
	}
	fmt.Println(c[*S]()[0].f)
	m := map[string]PS{"x": {f: 4}}
	fmt.Println(m["x"].f)
}
