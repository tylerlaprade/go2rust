// A channel declared beside another name, a, b := make(chan T), x, or with
// var is the bare channel a single := gives, so a go statement, a closure
// or another declaration copies its handle (#481).
package main

import "fmt"

func mark(start chan bool, done chan bool, xs []int) {
	<-start
	xs[0] = 9
	done <- true
}

func source() chan int {
	c := make(chan int, 1)
	c <- 5
	return c
}

func use(c chan int) { c <- 3 }

func together() {
	xs := []int{1, 2}
	start, done := make(chan bool), make(chan bool)
	go mark(start, done, xs)
	start <- true
	<-done
	fmt.Println(xs)

	results, n := make(chan int, 3), 3
	for i := 0; i < n; i++ {
		go func(v int) { results <- v * v }(i)
	}
	sum := 0
	for i := 0; i < n; i++ {
		sum += <-results
	}
	fmt.Println(sum)

	other := make(chan string, 1)
	alias, fresh := other, source()
	go func() { alias <- "via alias" }()
	fmt.Println(<-other, <-fresh)

	var outer chan int
	inner, label := outer, "nil chan"
	fmt.Println(inner == nil, label)

	chans := make(chan chan int, 1)
	chans <- make(chan int, 1)
	got, ok := <-chans, true
	go func() { got <- 7 }()
	fmt.Println(<-got, ok)

	a := make(chan int, 1)
	a, b := make(chan int, 1), 2
	go func() { a <- b }()
	fmt.Println(<-a)
}

func declared() {
	var outer chan int
	inner := outer
	fmt.Println(inner == nil, outer == nil)
	var typed chan int = make(chan int, 1)
	var untyped = make(chan int, 1)
	go use(typed)
	go use(untyped)
	fmt.Println(<-typed, <-untyped)
	copied := typed
	go use(copied)
	fmt.Println(<-typed)
	outer = make(chan int, 1)
	go use(outer)
	fmt.Println(<-outer)
	var c2 = typed
	var c3 chan int = untyped
	go use(c2)
	go use(c3)
	fmt.Println(<-typed, <-untyped)

	// The initializer reads the c it shadows.
	c := 2
	{
		var c = make(chan int, c)
		fmt.Println(cap(c))
	}
	chans := make(chan chan int, 1)
	chans <- make(chan int, 1)
	var got = <-chans
	copiedGot := got
	go use(copiedGot)
	fmt.Println(<-got)
	go use(got)
	fmt.Println(<-copiedGot)
	var none chan int = nil
	fmt.Println(none == nil)
}

// reassigned assigns channels declared with var together with other
// names, and declares channels in blocks, where they are gone after the
// block: the outer variables of their names are ints.
func reassigned() {
	chans := make(chan chan int, 1)
	chans <- make(chan int, 1)
	other := make(chan int, 1)
	var c = <-chans
	c, n := other, 0
	go use(c)
	fmt.Println(<-other, n)
	c, n = c, 1
	go use(c)
	fmt.Println(<-other, n)
	x := 5
	{
		var x = make(chan int, 1)
		go use(x)
		fmt.Println(<-x)
	}
	x++
	fmt.Println(x)
	// A typed declaration reads the c it shadows, and a comma-ok receive
	// assigns a received channel.
	{
		var c chan int = c
		go use(c)
		fmt.Println(<-c)
	}
	chans <- make(chan int, 1)
	var ok bool
	c, ok = <-chans
	fmt.Println(ok, n)
	// A block's c, n := c, 2 reads the c it shadows.
	{
		c, n := c, 2
		go use(c)
		fmt.Println(<-c, n)
	}
	// A channel declared from a map lookup is the channel the map holds,
	// and a missing key reads as the nil channel.
	byName := map[string]chan int{"c": make(chan int, 1)}
	var got = byName["c"]
	copied := got
	copied <- 4
	fmt.Println(<-byName["c"])
	var missing = byName["x"]
	fmt.Println(missing == nil)
	// c, fresh := nil, 3 assigns c the nil channel, and a comma-ok lookup
	// assigns c the channel the map holds, or nil for a missing key.
	c, fresh := nil, 3
	fmt.Println(c == nil, fresh)
	byName["c"] <- 5
	c, ok = byName["c"]
	fmt.Println(<-c, ok)
	c, ok = byName["x"]
	fmt.Println(c == nil, ok)
}

func main() {
	together()
	declared()
	reassigned()
}
