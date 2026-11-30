// A conversion to a defined map type shares the map, and a lookup, a
// comma-ok, len, an assignment and a range reach it through the
// conversion (#485).
package main

import "fmt"

type counts map[string]int

type moreCounts counts

func main() {
	m := moreCounts{"y": 2}
	fmt.Println(counts(m)["y"])
	v, ok := counts(m)["z"]
	fmt.Println(v, ok, len(counts(m)))
	counts(m)["w"] = 4
	fmt.Println(m["w"], len(m))
	for k, v := range counts(m) {
		_ = k
		_ = v
	}
}
