package main

import (
	"fmt"
	"sync"
	"time"
)

func count(wg *sync.WaitGroup) {
	defer wg.Done()
	days := []int{31, 28, 31}
	for i := 0; i <= len(days); i++ {
		fmt.Println(days[i])
	}
}

func idle(wg *sync.WaitGroup) {
	defer wg.Done()
	for {
		time.Sleep(time.Second)
	}
}

func main() {
	var wg sync.WaitGroup
	wg.Add(2)
	go idle(&wg)
	go count(&wg)
	wg.Wait()
	fmt.Println("never printed")
}
