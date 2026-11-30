// A type declared in a function and named like a type of go2rust's runtime
// helpers, GoChannel, or like std::sync::Mutex, takes another name at the
// top level, beside the program's channel (#458).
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

func main() {
	ch := make(chan int, 1)
	ch <- helperNamed()
	fmt.Println(<-ch)
	go func() { ch <- mutexNamed() }()
	fmt.Println(<-ch)
}
