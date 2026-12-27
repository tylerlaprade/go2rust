package main

import (
	"fmt"
	"os"
	"sync"
)

//go:noinline
func deep(n int) int {
	var block [64]int
	block[n%64] = n
	return deep(n+1) + block[(n+1)%64]
}

func main() {
	if len(os.Args) > 1 {
		var waiting sync.WaitGroup
		for range 16384 {
			waiting.Add(1)
			go func() {
				waiting.Done()
				select {}
			}()
		}
		waiting.Wait()
	}
	done := make(chan int)
	go func() { done <- deep(0) }()
	fmt.Println(<-done)
}
