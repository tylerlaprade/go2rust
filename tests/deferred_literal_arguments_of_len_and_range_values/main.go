// The arguments of a deferred function literal, defer func(n int) {...}(len(out)),
// are evaluated when the defer statement runs: len and cap are ints, and a
// range variable over strings is copied, so each deferred call sees the
// value it had then.
package main

import "fmt"

func lengths() (out []int) {
	defer func(n int) { out = append(out, n) }(len(out))
	out = append(out, 1, 2)
	defer func(c int) { out = append(out, c) }(cap(out[:1]))
	return out
}

func labels(words []string) (log []string) {
	for i, w := range words {
		defer func(n int, s string) { log = append(log, fmt.Sprint(n, s)) }(i, w)
	}
	for i, r := range "hé" {
		defer func(pos int, c rune) { log = append(log, fmt.Sprint(pos, string(c), c)) }(i, r)
	}
	return nil
}

func main() {
	fmt.Println(lengths())
	fmt.Println(labels([]string{"a", "b"}))
}
