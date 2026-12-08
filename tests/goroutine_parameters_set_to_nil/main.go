package main

import (
	"fmt"
	"sort"
)

func merge(a, b <-chan int) <-chan int {
	out := make(chan int)
	go func(a, b <-chan int) {
		defer close(out)
		for a != nil || b != nil {
			select {
			case v, ok := <-a:
				if !ok {
					a = nil
					continue
				}
				out <- v
			case v, ok := <-b:
				if !ok {
					b = nil
					continue
				}
				out <- v * 10
			}
		}
	}(a, b)
	return out
}

func mergeNamed(a, b <-chan int) []int {
	var got []int
	for a != nil || b != nil {
		select {
		case v, ok := <-a:
			if !ok {
				a = nil
				break
			}
			got = append(got, v)
		case v, ok := <-b:
			if !ok {
				b = nil
				break
			}
			got = append(got, -v)
		}
	}
	return got
}

func gen(vals ...int) <-chan int {
	c := make(chan int)
	go func() {
		for _, v := range vals {
			c <- v
		}
		close(c)
	}()
	return c
}

func main() {
	var all []int
	for v := range merge(gen(1, 2, 3), gen(4, 5)) {
		all = append(all, v)
	}
	sort.Ints(all)
	fmt.Println(all)
	got := mergeNamed(gen(7, 8), gen(9))
	sort.Ints(got)
	fmt.Println(got)
}
