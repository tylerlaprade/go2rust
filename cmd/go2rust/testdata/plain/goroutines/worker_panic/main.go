package main

import (
	"fmt"
	"sync"
	"time"
)

func main() {
	input := []int{4, 0}
	fmt.Println("before")
	divide(input)
	for {
		time.Sleep(time.Second)
	}
}

func divide(input []int) {
	out := make([]int, len(input))
	var wg sync.WaitGroup
	wg.Add(len(input))
	for i := range input {
		go func() {
			defer wg.Done()
			out[i] = 12 / input[i]
		}()
	}
	wg.Wait()
}
