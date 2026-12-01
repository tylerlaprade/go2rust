package main

import "fmt"

// An element of one []any assigned to another, or copied with copy, is a
// value of its own in the destination (#426).

type point struct{ x, y int }

func main() {
	d := []any{1, "two", nil, point{1, 2}}
	e := []any{nil, nil, nil, nil}
	for i := range d {
		e[i] = d[i]
	}
	e[0] = 5
	fmt.Println(d, e)

	var v any = 2.5
	e[1] = v
	v = "changed"
	fmt.Println(e[1], v)

	w := d[3]
	e[2] = w
	w = point{9, 9}
	fmt.Println(e[2], w, d[3])

	n := copy(e, d)
	fmt.Println(n, e)
	e[3] = point{3, 4}
	fmt.Println(d[3], e[3])

	shift := []any{"a", "b", "c", nil}
	copy(shift[1:], shift)
	fmt.Println(shift)

	tail := []any{nil, nil}
	copy(tail, d[2:])
	fmt.Println(tail, len(tail))

	e[0] = e[1]
	fmt.Println(e[0] == e[1], e)

	done := make(chan bool)
	go func() {
		copy(tail, e)
		tail[0] = d[1]
		done <- true
	}()
	<-done
	fmt.Println(tail, e[0])
}
