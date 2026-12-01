// A struct's slice field that was never set, or set to nil, prints as []
// like any nil slice (#466). Here the tasks come back from goroutines.
package main

import (
	"fmt"
	"sync"
)

type Task struct {
	ID   int
	Tags []string
}

type Tag string

var labels []Tag

// String reads the slice that holds the tag while the slice prints.
func (t Tag) String() string { return fmt.Sprint(string(t), len(labels)) }

func main() {
	var wg sync.WaitGroup
	var mu sync.Mutex
	tasks := make([]Task, 3)
	for i := 0; i < 3; i++ {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			t := Task{ID: i}
			if i == 1 {
				t.Tags = []string{"one"}
			}
			mu.Lock()
			tasks[i] = t
			mu.Unlock()
		}(i)
	}
	wg.Wait()
	for _, t := range tasks {
		fmt.Println(t.ID, t.Tags, len(t.Tags), t.Tags == nil)
		fmt.Printf("%v|%+v\n", t.Tags, t)
	}
	p := &tasks[1]
	p.Tags = nil
	fmt.Println(p.Tags, tasks[1].Tags)

	labels = []Tag{"a", "b"}
	fmt.Println(labels)
	local := labels
	fmt.Println(local)
}
