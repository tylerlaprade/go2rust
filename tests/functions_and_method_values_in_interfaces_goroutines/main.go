// A registry of handlers of several func types held as any, named
// functions and method values among them, dispatched from goroutines by a
// type switch.
package main

import (
	"fmt"
	"sort"
	"strings"
	"sync"
)

type Counter struct {
	mu sync.Mutex
	n  int
}

func (c *Counter) Inc() { c.mu.Lock(); c.n++; c.mu.Unlock() }

func upper(s string) string { return strings.ToUpper(s) }

func double(n int) int { return n * 2 }

func main() {
	c := &Counter{}
	handlers := map[string]any{"upper": upper, "double": double, "inc": c.Inc, "lit": func(s string) string { return s + s }}
	names := make([]string, 0, len(handlers))
	for name := range handlers {
		names = append(names, name)
	}
	sort.Strings(names)
	out := make([]string, len(names))
	var wg sync.WaitGroup
	for i, name := range names {
		handler := handlers[name]
		wg.Add(1)
		go func() {
			defer wg.Done()
			switch h := handler.(type) {
			case func(string) string:
				out[i] = name + ":" + h("go")
			case func(int) int:
				out[i] = fmt.Sprint(name, ":", h(21))
			case func():
				h()
				h()
				out[i] = name + ": done"
			}
		}()
	}
	wg.Wait()
	fmt.Println(out, c.n)
}
