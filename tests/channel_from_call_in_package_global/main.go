package main

import "fmt"

// A package variable of a channel type set by a call, of a function or of a
// function literal, holds the channel the call returns.

func mk() chan int {
	ch := make(chan int, 2)
	ch <- 9
	return ch
}

var c = mk()
var d = func() chan string { return make(chan string, 1) }()

func main() {
	c <- 10
	d <- "x"
	fmt.Println(<-c, <-c, <-d, len(c), cap(c))
}
