package main

import (
	"fmt"
	"sync"
)

type event struct {
	name string
	tags []string
}

type message struct {
	name string
	data any
}

func main() {
	e := event{name: "x", tags: []string{"a"}}
	count := 1
	for _, d := range []string{e.name, "y", e.tags[0]} {
		e.name = d + "!"
		e.tags[0] += d
		count++
	}
	fmt.Println(e.name, e.tags, count)

	for i, n := range [2]int{count, count * 2} {
		count += n + i
	}
	fmt.Println(count)

	scores := map[string]int{"a": 1, "b": 2}
	var mu sync.Mutex
	var wg sync.WaitGroup
	wg.Add(1)
	go func() {
		defer wg.Done()
		mu.Lock()
		defer mu.Unlock()
		for _, k := range []string{"a", "b"} {
			for _, v := range []int{scores[k], scores["a"] + 10} {
				scores[k] += v
				scores["a"]++
			}
		}
	}()
	wg.Wait()
	fmt.Println(scores)

	p := &event{name: "p"}
	for _, s := range []*string{&p.name, &e.name} {
		*s += "?"
		p.name += "."
	}
	fmt.Println(p.name, e.name)

	handlers := map[string]func(any) string{}
	for _, m := range []message{{"x", 1}, {"y", "two"}} {
		data := m.data
		for _, d := range []any{data, m.name} {
			handlers[m.name+fmt.Sprint(d)] = func(extra any) string { return fmt.Sprint(d, "/", extra) }
		}
	}
	for _, k := range []string{"x1", "xx", "ytwo", "yy"} {
		fmt.Print(handlers[k](k), " ")
	}
	fmt.Println()
}
