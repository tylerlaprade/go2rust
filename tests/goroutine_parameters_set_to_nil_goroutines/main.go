package main

import (
	"fmt"
	"sort"
	"strings"
)

// A goroutine started with channel and slice arguments reassigns them: a
// channel set to nil turns its select case off once it is closed.
func fanIn(names <-chan string, nums <-chan int, out chan<- string) {
	go func(names <-chan string, nums <-chan int, seen []string) {
		defer close(out)
		for names != nil || nums != nil {
			select {
			case n, ok := <-names:
				if !ok {
					names = nil
					continue
				}
				seen = append(seen, n)
				out <- strings.ToUpper(n)
			case v, ok := <-nums:
				if !ok {
					nums = nil
					continue
				}
				out <- fmt.Sprint(v * v)
			}
		}
		out <- fmt.Sprint("seen ", len(seen))
	}(names, nums, nil)
}

func main() {
	names := make(chan string)
	nums := make(chan int)
	out := make(chan string)
	fanIn(names, nums, out)
	go func() {
		for _, n := range []string{"ann", "bo"} {
			names <- n
		}
		close(names)
	}()
	go func() {
		for i := 1; i <= 3; i++ {
			nums <- i
		}
		close(nums)
	}()
	var got []string
	for s := range out {
		got = append(got, s)
	}
	sort.Strings(got)
	fmt.Println(got)
}
