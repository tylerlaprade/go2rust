package main

import "fmt"

// A channel parameter takes the channel itself however the function is
// reached: by name, as a func value, through an interface, as a method
// value, or from a struct field.
type Sender interface {
	Send(c chan int, v int)
}

type S struct{}

func (S) Send(c chan int, v int) { c <- v }

func addc(x, y int, c chan int) { c <- x + y }

func pair(ch chan int) [2]chan int { return [2]chan int{ch, ch} }

func capacity(ch chan int) int { return cap(ch) }

type Worker struct {
	run func(chan int)
}

var pairs = pair(make(chan int))

var size = capacity(make(chan int, 3))

func main() {
	c := make(chan int, 4)
	var s Sender = S{}
	s.Send(c, 1)
	fmt.Println(<-c)

	var fc func(int, int, chan int)
	fc = addc
	fc(2, 3, c)
	fmt.Println(<-c)

	w := Worker{run: func(ch chan int) { ch <- 9 }}
	w.run(c)
	fmt.Println(<-c)

	m := S{}.Send
	m(c, 4)
	fmt.Println(<-c)

	local := pair(make(chan int))
	fmt.Println(pairs[0] == pairs[1], local[0] == local[1], size, capacity(make(chan int, 5)))

	var nilCh chan int
	fmt.Println(capacity(nilCh), capacity(nil))
	fv := capacity
	fmt.Println(fv(nil), fv(make(chan int, 2)), fv(c))
}
