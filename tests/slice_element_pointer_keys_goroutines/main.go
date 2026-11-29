package main

import "fmt"

// Pointers to one slice element are one map key, however each was taken,
// and pointers to different elements, or to an element of another
// backing array, are different keys (#430).

func main() {
	s := []int{1, 2, 3}
	p1 := &s[0]
	p2 := &s[0]
	m := map[*int]string{p1: "first"}
	fmt.Println(p1 == p2, m[p2], len(m))
	m[&s[0]] = "again"
	fmt.Println(len(m), m[p1])

	m[&s[1]] = "second"
	tail := s[1:]
	fmt.Println(len(m), m[&tail[0]], &tail[0] == &s[1])

	seen := map[*int]bool{}
	for i := range s {
		seen[&s[i]] = true
	}
	for i := range s {
		if !seen[&s[i]] {
			fmt.Println("missing", i)
		}
	}
	fmt.Println(len(seen))

	old := &s[2]
	s = append(s, 4, 5, 6, 7)
	fmt.Println(old == &s[2], seen[&s[2]], seen[old])
	*old = 30
	fmt.Println(*old, s[2])

	done := make(chan bool)
	go func() {
		seen[&s[0]] = false
		done <- true
	}()
	<-done
	fmt.Println(len(seen), seen[&s[0]])
}
