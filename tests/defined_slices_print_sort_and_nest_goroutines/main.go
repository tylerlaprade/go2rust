package main

import (
	"fmt"
	"sort"
	"sync"
)

type Person struct {
	Name string
	Age  int
}

type People []Person

type Task struct{ ID int }

func (t *Task) String() string { return fmt.Sprintf("task#%d", t.ID) }

type Tasks []*Task

type Teams []People

func main() {
	groups := Teams{{{"Ann", 30}, {"Bob", 25}}, {{"Cid", 41}, {"Dee", 22}, {"Eve", 35}}, nil}
	var wg sync.WaitGroup
	reports := make([]string, len(groups))
	for i, g := range groups {
		wg.Add(1)
		go func(i int, g People) {
			defer wg.Done()
			sort.Slice(g, func(a, b int) bool { return g[a].Age < g[b].Age })
			reports[i] = fmt.Sprintf("%d: %v", i, g)
		}(i, g)
	}
	wg.Wait()
	for _, r := range reports {
		fmt.Println(r)
	}
	fmt.Println(groups)
	fmt.Printf("%+v\n", groups[0])

	results := make(chan Tasks)
	go func() {
		results <- Tasks{{1}, {2}, {3}}
		close(results)
	}()
	for ts := range results {
		fmt.Println(ts, len(ts))
	}
}
