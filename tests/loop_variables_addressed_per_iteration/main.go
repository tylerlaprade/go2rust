// The address of a three-clause for loop's variable, &i: each iteration
// has a variable of its own, as Go 1.22 gives, so the pointers taken in
// different iterations see different values, and a write through the
// pointer still reaches the loop.
package main

import "fmt"

type Cursor struct {
	pos *int
}

func main() {
	var ptrs []*int
	for i := 0; i < 4; i++ {
		ptrs = append(ptrs, &i)
	}
	for _, p := range ptrs {
		fmt.Print(*p, " ")
	}
	fmt.Println()

	var seen []*int
	for i := 0; i < 10; i++ {
		p := &i
		*p += 2
		seen = append(seen, p)
	}
	for _, p := range seen {
		fmt.Print(*p, " ")
	}
	fmt.Println(len(seen))

	var odd []*int
	for i := 0; i < 6; i++ {
		if i%2 == 0 {
			continue
		}
		odd = append(odd, &i)
	}
	fmt.Println(*odd[0], *odd[1], *odd[2])

	var cursors []Cursor
outer:
	for i, j := 0, 10; i < j; i, j = i+1, j-3 {
		for k := 0; k < 2; k++ {
			if k == 1 && i == 1 {
				continue outer
			}
		}
		cursors = append(cursors, Cursor{&j})
	}
	for _, c := range cursors {
		fmt.Print(*c.pos, " ")
	}
	fmt.Println()
}
