// Goroutines calling methods whose variadic arguments read fields of
// defined string types under a mutex: each argument is read before the
// call, which can then write the fields it read.
package main

import (
	"fmt"
	"sort"
	"strings"
	"sync"
)

type Topic string

type Event struct {
	Topic Topic
	Seq   int
}

type Bus struct {
	mu    sync.Mutex
	last  Topic
	lines []string
}

func (b *Bus) Publishf(format string, args ...any) {
	b.lines = append(b.lines, fmt.Sprintf(format, args...))
	b.last = Topic(fmt.Sprint(args[0]))
}

func (b *Bus) Handle(e Event) {
	b.mu.Lock()
	defer b.mu.Unlock()
	b.Publishf("%s#%d after %s", e.Topic, e.Seq, b.last)
}

func main() {
	b := &Bus{last: "start"}
	var wg sync.WaitGroup
	for i, t := range []Topic{"red", "green", "blue", "red"} {
		wg.Add(1)
		go func() {
			defer wg.Done()
			b.Handle(Event{t, i})
		}()
	}
	wg.Wait()
	sort.Strings(b.lines)
	for _, l := range b.lines {
		event, _, found := strings.Cut(l, " after ")
		fmt.Println(event, found)
	}
	topics := map[Topic]int{}
	results := make(chan Event, 4)
	for i := 0; i < 4; i++ {
		e := Event{Topic(fmt.Sprint("t", i%2)), i}
		wg.Add(1)
		go func() {
			defer wg.Done()
			b.mu.Lock()
			b.Publishf("%s %d", e.Topic, e.Seq)
			b.mu.Unlock()
			results <- e
		}()
	}
	wg.Wait()
	close(results)
	for e := range results {
		topics[e.Topic] += e.Seq
	}
	fmt.Println(topics, len(b.lines))
}
