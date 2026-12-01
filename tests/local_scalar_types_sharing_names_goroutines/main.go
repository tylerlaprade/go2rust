package main

import (
	"fmt"
	"sync"
)

type step bool

type counter struct{ n int }

func (c *counter) run() {
	type step int
	var wg sync.WaitGroup
	var mu sync.Mutex
	total := step(0)
	for i := 1; i <= 3; i++ {
		wg.Add(1)
		go func(s step) {
			defer wg.Done()
			mu.Lock()
			total += s
			mu.Unlock()
		}(step(i))
	}
	wg.Wait()
	c.n = int(total)
	fmt.Println(total, c.n)
}

func labels() {
	type step string
	results := make(chan step, 2)
	go func() { results <- step("a") }()
	go func() { results <- step("b") }()
	got := []step{<-results, <-results}
	if got[0] > got[1] {
		got[0], got[1] = got[1], got[0]
	}
	var x any = got[1]
	fmt.Printf("%v %v %T\n", got, x, x)
}

func main() {
	c := &counter{}
	c.run()
	labels()
	var s step = true
	fmt.Println(s)
}
