package main

import (
	"fmt"
	"sync"
)

func deep(n int) int {
	var a [64]int
	if n == 0 {
		return 0
	}
	a[n%64] = n
	return deep(n-1) + a[(n+1)%64] + 1
}

func main() {
	depth := make(chan int)
	go func() { depth <- deep(600000) }()
	fmt.Println("a goroutine:", <-depth)

	var waiting, done sync.WaitGroup
	release := make(chan struct{})
	for range 200 {
		waiting.Add(1)
		done.Go(func() {
			waiting.Done()
			<-release
		})
	}
	waiting.Wait()
	go func() { depth <- deep(600000) }()
	fmt.Println("a goroutine beside 200 others:", <-depth)
	close(release)
	done.Wait()
}
