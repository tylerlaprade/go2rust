// Range variables redeclared in their loop's body: i, w := i, w captured by
// closures, i := i * 2 over an int read by the next statement, and
// s := strings.ToUpper(s) over strings.
package main

import (
	"fmt"
	"strings"
)

func main() {
	words := []string{"go", "rust", "zig"}
	var fns []func() string
	for i, w := range words {
		i, w := i, w
		fns = append(fns, func() string { return fmt.Sprint(i, w) })
	}
	for _, f := range fns {
		fmt.Print(f(), " ")
	}
	fmt.Println()

	total := 0
	for i := range 5 {
		i := i * 2
		total += i
	}
	fmt.Println(total)

	var out []string
	for _, s := range words {
		s := strings.ToUpper(s)
		if len(s) > 2 {
			s += "!"
		}
		out = append(out, s)
	}
	fmt.Println(out, words)
}
