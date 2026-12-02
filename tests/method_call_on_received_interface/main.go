package main

import "fmt"

// A method called on a value received from a channel of interface values,
// as (<-c).Name(), runs on the received value.

type Named interface{ Name() string }

type S string

func (s S) Name() string { return "S:" + string(s) }

type T struct{ n int }

func (t *T) Name() string { return fmt.Sprint("T:", t.n) }

func main() {
	c := make(chan Named, 2)
	c <- S("hi")
	c <- &T{3}
	fmt.Println((<-c).Name(), (<-c).Name())
}
