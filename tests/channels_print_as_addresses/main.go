// fmt prints a channel as its address and a nil channel as <nil>: through
// Println, Sprint and Printf, from a variable, a field and a goroutine's
// channel.
package main

import "fmt"

type pipe struct {
	in  chan int
	out chan<- string
}

func main() {
	ch := make(chan int)
	var nilch chan int
	s := fmt.Sprint(ch)
	fmt.Println(len(s) > 2 && s[:2] == "0x", nilch == nil)
	fmt.Println(nilch)
	fmt.Printf("%v %T\n", nilch, ch)
	p := pipe{in: make(chan int)}
	fmt.Println(p.out, fmt.Sprint(p.in)[:2])
	done := make(chan bool, 1)
	go func() { done <- true }()
	<-done
	fmt.Println(fmt.Sprint(done)[:2])
}
