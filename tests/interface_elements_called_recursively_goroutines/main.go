// A method called on an interface value read from a slice element, a map
// entry or a call result, where the method reaches the same value again,
// in goroutines.
package main

import (
	"fmt"
	"sync"
)

type Node interface {
	Eval(depth int) int
}

type Leaf int

func (l Leaf) Eval(int) int { return int(l) }

type Branch struct {
	kids []Node
}

func (b *Branch) Eval(depth int) int {
	if depth == 0 {
		return 1
	}
	sum := 0
	for i := range b.kids {
		sum += b.kids[i].Eval(depth - 1)
	}
	return sum
}

type Rules map[string]Node

type Ref struct {
	rules Rules
	name  string
}

func (r Ref) Eval(depth int) int {
	if depth == 0 {
		return 0
	}
	return 1 + r.rules[r.name].Eval(depth-1)
}

var registry []Node

func lookup(i int) Node { return registry[i] }

type Countdown struct{ at int }

func (c Countdown) Eval(depth int) int {
	if depth == 0 {
		return c.at
	}
	return lookup(c.at).Eval(depth-1) + 1
}

func main() {
	b := &Branch{}
	b.kids = []Node{Leaf(2), b, Leaf(3)}
	nodes := []Node{Leaf(1), nil}
	nodes[1] = &Branch{kids: nodes}
	rules := Rules{}
	rules["loop"] = Ref{rules, "loop"}
	registry = []Node{Countdown{1}, Countdown{0}}

	results := make([]int, 4)
	var wg sync.WaitGroup
	wg.Add(4)
	go func() { defer wg.Done(); results[0] = b.Eval(3) }()
	go func() { defer wg.Done(); results[1] = nodes[1].Eval(4) }()
	go func() { defer wg.Done(); results[2] = rules["loop"].Eval(5) }()
	go func() { defer wg.Done(); results[3] = lookup(0).Eval(6) }()
	wg.Wait()
	fmt.Println(results)
}
