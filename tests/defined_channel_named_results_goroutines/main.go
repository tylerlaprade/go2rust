package main

import (
	"fmt"
	"sort"
	"sync"
)

type Results chan string

// A function returns the channels it starts goroutines on through named
// results, as the 2,3,5 program in Go's own tests does.
func fanOut(names []string) (out Results, done chan struct{}) {
	out = make(Results, len(names))
	done = make(chan struct{})
	var wg sync.WaitGroup
	for _, n := range names {
		wg.Add(1)
		go func(out Results, n string) {
			defer wg.Done()
			out <- "hi " + n
		}(out, n)
	}
	go func(done chan struct{}) {
		wg.Wait()
		close(out)
		close(done)
	}(done)
	return
}

func main() {
	out, done := fanOut([]string{"b", "a", "c"})
	<-done
	var got []string
	for s := range out {
		got = append(got, s)
	}
	sort.Strings(got)
	fmt.Println(got)
}
