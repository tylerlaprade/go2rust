package main

import (
	"fmt"
	"sort"
	"sync"
)

// A map keyed by an interface holds pointers whose String reads the map.
// The keys are the pointers: two of them with the same String are two keys.
type Obj interface {
	String() string
}

type Node struct {
	name string
}

var registry = map[Obj]int{}

func (n *Node) String() string { return fmt.Sprintf("%s(of %d)", n.name, len(registry)) }

type Label string

func (l Label) String() string { return "label " + string(l) }

func main() {
	a := &Node{name: "a"}
	b := &Node{name: "b"}
	twin := &Node{name: "a"}
	registry[a] = 1
	registry[b] = 2
	registry[twin] = 3
	registry[Label("x")] = 4
	registry[Label("x")] += 10
	fmt.Println(len(registry), registry[a], registry[b], registry[twin], registry[Label("x")])

	delete(registry, b)
	_, hasB := registry[b]
	fmt.Println(len(registry), hasB, registry[&Node{name: "a"}])

	var names []string
	var mu sync.Mutex
	var wg sync.WaitGroup
	for k, v := range registry {
		wg.Add(1)
		go func() {
			defer wg.Done()
			text := fmt.Sprintf("%v=%d", k, v)
			mu.Lock()
			names = append(names, text)
			mu.Unlock()
		}()
	}
	wg.Wait()
	sort.Strings(names)
	fmt.Println(names)
}
