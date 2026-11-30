// A type declared in a function and named like a type of go2rust's runtime
// helpers, GoChannel, or like std::sync::Mutex, takes another name at the
// top level, beside the program's channel (#458). One named like Rust's
// Display skips the name of a local collection type, Display_, which stays
// in its function, and one named like a constant's Rust name, LIMIT for
// limit, takes another name too.
package main

import "fmt"

func helperNamed() int {
	type GoChannel int
	var g GoChannel = 3
	g++
	return int(g)
}

func mutexNamed() int {
	type Mutex int
	m := Mutex(4)
	return int(m * 2)
}

func displayNamed() int {
	type Display int
	type Display_ []int
	var d Display = 2
	xs := Display_{1, 2}
	return int(d) + len(xs)
}

const limit = 2

func limitNamed() int {
	type LIMIT int
	var x LIMIT = 3
	return int(x) + limit
}

func main() {
	ch := make(chan int, 1)
	ch <- helperNamed()
	fmt.Println(<-ch)
	go func() { ch <- mutexNamed() }()
	fmt.Println(<-ch)
	fmt.Println(displayNamed())
	fmt.Println(limitNamed())
}
