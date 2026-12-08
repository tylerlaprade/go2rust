package main

import (
	"fmt"
	"sort"
	"sync"
)

type Stage struct {
	in, out chan int
}

// A pipeline whose stages share channels through their fields: each
// stage's input is the previous stage's output.
func main() {
	stages := make([]*Stage, 3)
	for i := range stages {
		stages[i] = &Stage{out: make(chan int, 4)}
		if i > 0 {
			stages[i].in = stages[i-1].out
		}
	}
	first := &Stage{}
	first.out = make(chan int)
	stages[0].in = first.out
	var wg sync.WaitGroup
	for i, s := range stages {
		wg.Add(1)
		go func(i int, s *Stage) {
			defer wg.Done()
			defer close(s.out)
			for v := range s.in {
				s.out <- v + (i+1)*10
			}
		}(i, s)
	}
	go func() {
		for v := 1; v <= 3; v++ {
			first.out <- v
		}
		close(first.out)
	}()
	var got []int
	for v := range stages[2].out {
		got = append(got, v)
	}
	wg.Wait()
	sort.Ints(got)
	fmt.Println(got, stages[1].in == stages[0].out)
}
