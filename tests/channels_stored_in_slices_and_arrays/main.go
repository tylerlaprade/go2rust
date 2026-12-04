// A channel stored into an element of a slice, an array, an array through a
// pointer, an array field or a slice in a map: each worker of a fan-out
// gets a channel of its own in a slice, and the results come back in order.
package main

import (
	"fmt"
	"sort"
	"sync"
)

type hub struct{ outs [2]chan int }

func main() {
	const workers = 3
	inputs := make([]chan int, workers)
	results := make(chan string, 16)
	var wg sync.WaitGroup
	for w := 0; w < workers; w++ {
		inputs[w] = make(chan int, 4)
		wg.Add(1)
		go func(id int, in <-chan int) {
			defer wg.Done()
			for n := range in {
				results <- fmt.Sprintf("worker %d: %d", id, n*n)
			}
		}(w, inputs[w])
	}
	for i := 1; i <= 6; i++ {
		inputs[i%workers] <- i
	}
	for _, in := range inputs {
		close(in)
	}
	wg.Wait()
	close(results)
	var lines []string
	for r := range results {
		lines = append(lines, r)
	}
	sort.Strings(lines)
	for _, l := range lines {
		fmt.Println(l)
	}

	nums := new([2]int)
	nums[1] = 5
	chans := new([2]chan int)
	for i := range chans {
		chans[i] = make(chan int, 1)
	}
	chans[0] <- 7
	fmt.Println(nums[1], <-chans[0], len(chans))
	var arr [3]chan string
	arr[2] = make(chan string, 1)
	arr[2] <- "x"
	fmt.Println(<-arr[2])
	pa := &arr
	pa[1] = make(chan string, 1)
	pa[1] <- "y"
	fmt.Println(<-arr[1])
	pa[0] = nil
	fmt.Println(pa[0] == nil)
	h := &hub{}
	h.outs[0] = make(chan int, 1)
	h.outs[0] <- 4
	fmt.Println(<-h.outs[0], h.outs[1] == nil)
	m := map[string][]chan int{"a": make([]chan int, 1)}
	m["a"][0] = make(chan int, 1)
	m["a"][0] <- 5
	fmt.Println(<-m["a"][0])
}
