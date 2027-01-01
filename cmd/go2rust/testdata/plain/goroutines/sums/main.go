package main

import (
	"fmt"
	"sync"
)

func main() {
	limit := 1000
	odd, even := 0, 0
	var wg sync.WaitGroup
	wg.Add(2)
	go func() {
		defer wg.Done()
		for i := 1; i < limit; i += 2 {
			odd += i
		}
	}()
	go func() {
		defer wg.Done()
		for i := 0; i < limit; i += 2 {
			even += i
		}
	}()
	wg.Wait()
	fmt.Println(odd, even, odd+even)
}
