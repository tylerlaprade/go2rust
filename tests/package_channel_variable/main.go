package main

import "fmt"

// A package-level channel variable is assigned in main and used by
// goroutines, which reach it as a package-level variable, not as a capture.

var results chan int

var done = make(chan bool)

func worker(n int) {
	results <- n * n
}

func main() {
	results = make(chan int, 3)
	for i := 1; i <= 3; i++ {
		go worker(i)
	}
	go func() {
		sum := 0
		for i := 0; i < 3; i++ {
			sum += <-results
		}
		fmt.Println("sum", sum)
		done <- true
	}()
	<-done
	results = nil
	fmt.Println(results == nil)
}
