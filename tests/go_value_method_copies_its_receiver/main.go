package main

import (
	"fmt"
	"sync"
)

type Account struct {
	Owner   string
	Balance int
}

func (a Account) Report(start <-chan bool, out chan<- string) {
	<-start
	out <- fmt.Sprintf("%s has %d", a.Owner, a.Balance)
}

type Shape interface {
	Describe(start <-chan bool, out chan<- string)
}

type Square struct{ Side int }

func (s Square) Describe(start <-chan bool, out chan<- string) {
	<-start
	out <- fmt.Sprintf("square %d", s.Side)
}

type Circle struct{ Radius int }

func (c Circle) Describe(start <-chan bool, out chan<- string) {
	<-start
	out <- fmt.Sprintf("circle %d", c.Radius)
}

type Counter struct {
	mu sync.Mutex
	n  int
}

func (c *Counter) Add(wg *sync.WaitGroup) {
	defer wg.Done()
	c.mu.Lock()
	c.n++
	c.mu.Unlock()
}

func main() {
	start := make(chan bool)
	out := make(chan string)

	acct := Account{Owner: "ada", Balance: 10}
	go acct.Report(start, out)
	acct.Balance = 99
	acct.Owner = "bob"
	close(start)
	fmt.Println(<-out)
	fmt.Println(acct.Owner, acct.Balance)

	start = make(chan bool)
	var shape Shape = Square{Side: 3}
	go shape.Describe(start, out)
	shape = Circle{Radius: 7}
	close(start)
	fmt.Println(<-out)

	// A pointer method's goroutine shares the variable.
	var wg sync.WaitGroup
	counter := Counter{}
	for i := 0; i < 5; i++ {
		wg.Add(1)
		go counter.Add(&wg)
	}
	wg.Wait()
	fmt.Println(counter.n)
}
