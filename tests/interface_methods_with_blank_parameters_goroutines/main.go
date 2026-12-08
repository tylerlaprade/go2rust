package main

import (
	"fmt"
	"sort"
	"sync"
)

// An interface method with a blank parameter, called on goroutines through
// a struct that embeds the interface.
type Sink interface {
	Write(_ int, msg string)
}

type memSink struct {
	mu   sync.Mutex
	msgs []string
}

func (m *memSink) Write(id int, msg string) {
	m.mu.Lock()
	m.msgs = append(m.msgs, fmt.Sprintf("%d:%s", id, msg))
	m.mu.Unlock()
}

type prefixed struct {
	Sink
	prefix string
}

func (p prefixed) Write(id int, msg string) { p.Sink.Write(id, p.prefix+msg) }

func main() {
	mem := &memSink{}
	var s Sink = prefixed{Sink: mem, prefix: "> "}
	var wg sync.WaitGroup
	for i := 0; i < 4; i++ {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			s.Write(i, fmt.Sprint("job", i))
		}(i)
	}
	wg.Wait()
	sort.Strings(mem.msgs)
	fmt.Println(mem.msgs)
}
