package main

import (
	"fmt"
	"sync"
)

func main() {
	input := []int{4, 0}
	fmt.Println("before")
	divide(input)
	fmt.Println("after")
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
	fmt.Println(out[0])
}
