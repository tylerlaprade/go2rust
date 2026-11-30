// A channel variable that a goroutine captures and that is assigned after
// the goroutine starts lives in a cell both share, so the goroutine sends
// on the channel the variable holds when it sends. A parallel assignment
// writes that cell's channel bare, as it writes a struct's channel field
// (#492).
package main

import "fmt"

type holder struct {
	ch chan int
}

func parallelInGoroutine() {
	other := make(chan int, 1)
	c := make(chan int, 1)
	n := 0
	c, n = other, 1
	done := make(chan bool)
	go func() {
		c, n = make(chan int, 1), 2
		c <- n
		fmt.Println(<-c)
		done <- true
	}()
	<-done
	fmt.Println(n)
	c <- 7
	fmt.Println(len(other), len(c))
}

func reboundAfterStart() {
	c := make(chan int, 1)
	next := make(chan int, 1)
	ready := make(chan bool)
	done := make(chan bool)
	go func() {
		<-ready
		c <- 1
		done <- true
	}()
	c = next
	ready <- true
	<-done
	fmt.Println(len(next))
}

func fieldInParallel() {
	h := &holder{}
	var n int
	h.ch, n = make(chan int, 1), 3
	h.ch <- n
	fmt.Println(<-h.ch)
}

func main() {
	parallelInGoroutine()
	reboundAfterStart()
	fieldInParallel()
}
