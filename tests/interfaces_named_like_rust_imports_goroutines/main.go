package main

import (
	"fmt"
	"sort"
	"sync"
)

type Any = interface{}

type Ord interface {
	Less(other Ord) bool
}

type Duration interface {
	Seconds() int
}

type Wrapped interface{ Ord }

type num int

func (n num) Less(other Ord) bool { return n < other.(num) }
func (n num) Seconds() int        { return int(n) * 60 }

type Nothing interface{}

type AlsoNothing interface{ Nothing }

func total(ds []Duration) int {
	sum := 0
	for _, d := range ds {
		sum += d.Seconds()
	}
	return sum
}

func main() {
	var a Any = "alias"
	fmt.Println(a)
	items := []Ord{num(3), num(1), num(2)}
	sort.Slice(items, func(i, j int) bool { return items[i].Less(items[j]) })
	fmt.Println(items)
	var w Wrapped = num(9)
	fmt.Println(w.Less(num(10)), total([]Duration{num(1), num(2)}))
	type Local interface{}
	var l Local = 4.5
	var n Nothing = l
	var an AlsoNothing = n
	fmt.Println(l, n, an)
	var mu sync.Mutex
	var wg sync.WaitGroup
	results := map[int]Nothing{}
	for i := 0; i < 3; i++ {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			mu.Lock()
			results[i] = num(i)
			mu.Unlock()
		}(i)
	}
	wg.Wait()
	fmt.Println(len(results), results[2])
}
