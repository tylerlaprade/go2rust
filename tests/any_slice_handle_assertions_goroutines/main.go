// A map or slice taken out of a []any element by a type assertion is the
// one the element holds: writes through it reach it, and len, range and
// index read it (#429), here with a goroutine writing through one too.
package main

import (
	"fmt"
	"sort"
)

func main() {
	s := []any{map[string]int{}}
	s[0].(map[string]int)["k"] = 3
	fmt.Println(s[0].(map[string]int)["k"], len(s[0].(map[string]int)))

	m := map[string]int{"a": 1}
	items := []any{m, []int{1, 2}, "x"}
	items[0].(map[string]int)["b"] = 2
	fmt.Println(len(m), m["b"])
	items[1].([]int)[0] = 9
	fmt.Println(items[1], len(items[1].([]int)))

	keys := []string{}
	for k := range items[0].(map[string]int) {
		keys = append(keys, k)
	}
	sort.Strings(keys)
	fmt.Println(keys)

	if inner, ok := items[0].(map[string]int); ok {
		inner["c"] = 3
	}
	fmt.Println(len(m))

	doc := []any{map[string]any{"name": "a"}}
	doc[0].(map[string]any)["n"] = 2
	fmt.Println(doc[0].(map[string]any)["n"], len(doc[0].(map[string]any)))

	i := 0
	items[i].(map[string]int)["d"] = 4
	fmt.Println(m["d"])

	// An asserted slice boxed again is the slice, which asserts back.
	reboxed := []any{items[1].([]int), items[0].(map[string]int)}
	back, ok := reboxed[0].([]int)
	back[1] = 8
	fmt.Println(back, ok, items[1], len(reboxed[1].(map[string]int)))
	var single any = items[1].([]int)
	fmt.Println(single.([]int)[1])
	raw := []any{[]byte("hi")}
	fmt.Println(string(raw[0].([]byte)), len(raw[0].([]byte)))

	done := make(chan bool)
	go func() {
		items[0].(map[string]int)["e"] = 5
		done <- true
	}()
	<-done
	fmt.Println(m["e"])
}
