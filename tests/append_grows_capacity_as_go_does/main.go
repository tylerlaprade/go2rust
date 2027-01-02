package main

import "fmt"

type point struct{ x, y, z int }

var kept []any

func grown[T any](name string, start []T, more ...T) {
	s := append(start, more...)
	kept = append(kept, s)
	fmt.Println(name, len(s), cap(s))
}

func oneByOne[T any](name string, n int, v T) {
	var s []T
	last := -1
	fmt.Print(name)
	for range n {
		s = append(s, v)
		if cap(s) != last {
			last = cap(s)
			fmt.Print(" ", last)
		}
	}
	kept = append(kept, s)
	fmt.Println()
}

func main() {
	var ints []int
	ints = append(ints, 1, 2, 3, 4, 5)
	kept = append(kept, ints)
	fmt.Println("five ints", len(ints), cap(ints))

	var bytes []byte
	bytes = append(bytes, 'a')
	kept = append(kept, bytes)
	fmt.Println("one byte", len(bytes), cap(bytes))

	bytes = append(bytes, "a string past the first eight"...)
	kept = append(kept, bytes)
	fmt.Println("bytes of a string", len(bytes), cap(bytes))

	var big []int
	for i := range 600 {
		big = append(big, i)
	}
	kept = append(kept, big)
	fmt.Println("600 ints", len(big), cap(big))

	grown("empty structs", nil, struct{}{}, struct{}{})
	grown("three strings", nil, "a", "b", "c")
	grown("three points", nil, point{}, point{}, point{})
	grown("three pointers", nil, &point{}, nil, nil)
	grown("past twice the old", make([]int32, 3, 4), 1, 2, 3, 4, 5, 6, 7, 8)
	grown("from 300", make([]int, 300), 1)
	grown("past the size classes", make([]byte, 40000), 1)

	oneByOne("bytes", 3000, byte(1))
	oneByOne("ints", 3000, 1)
	oneByOne("strings", 3000, "s")
	oneByOne("points", 3000, point{})
	oneByOne("interfaces", 3000, any(1))
}
