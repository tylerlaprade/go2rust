package main

import "fmt"

// Emptying a map one entry at a time, each by a range that deletes the
// entry it meets and breaks, takes time about linear in the map's size:
// each range must not look again at every entry deleted before.
func main() {
	const n = 500000
	m := map[int]int{}
	for i := 0; i < n; i++ {
		m[i] = i
	}
	sum := 0
	for i := 0; i < n; i++ {
		for k, v := range m {
			sum += v
			delete(m, k)
			break
		}
	}
	fmt.Println(len(m), sum == n*(n-1)/2)
}
