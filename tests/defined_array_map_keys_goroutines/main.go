package main

import "fmt"

// A defined array type keys a map directly: a literal key, elided in a map
// literal or written out in an index, is the type's value, and keys
// compare and order by their elements.
type Grid [2][2]int
type Vec3 [3]int

// The same program with a goroutine, so every value is behind a lock.
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	gk := map[Grid]string{{{1, 2}, {3, 4}}: "g"}
	gk[Grid{{0, 0}, {0, 1}}] = "h"
	fmt.Println(gk[Grid{{1, 2}, {3, 4}}], len(gk), gk)
	v := Vec3{1, 2, 3}
	counts := map[Vec3]int{}
	counts[v]++
	counts[Vec3{1, 2, 3}]++
	counts[Vec3{}]++
	fmt.Println(counts[v], len(counts), counts)
	for k, c := range counts {
		if c == 2 {
			fmt.Println(k, k[0])
		}
	}
}
