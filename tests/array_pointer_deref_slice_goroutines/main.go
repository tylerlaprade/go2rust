package main

import "fmt"

// Slicing the array a pointer points at, as (*p)[lo:hi], shares the
// array's elements, as p[lo:hi] and arr[lo:hi] do. The arrays are longer
// than 32 elements, past which a Rust array has no Default. The same program
// with a goroutine, so every value is behind a lock.

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	a := new([40]int)
	b := (*a)[5:30]
	c := a[5:30]
	var arr [40]int
	d := arr[1:3]
	p := &arr
	e := (*p)[2:4:10]
	b[0] = 7
	c[1] = 8
	d[0] = 9
	e[1] = 6
	fmt.Println(a[5], a[6], arr[1], arr[3], len(b), cap(b), len(c), cap(c), cap(d), cap(e))
}
