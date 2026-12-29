package main

import "fmt"

func main() {
	results := make(chan int)
	for i := 1; i <= 3; i++ {
		go func() { results <- i * i }()
	}
	sum := 0
	for range 3 {
		sum += <-results
	}
	fmt.Println(sum)
}
