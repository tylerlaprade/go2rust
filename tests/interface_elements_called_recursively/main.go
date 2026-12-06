// A method called on an interface value read from a slice element, a map
// entry or a call result, where the method reaches the same value again.
package main

import "fmt"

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

type Counter struct {
	n     int
	peers []Node
}

func (c *Counter) Eval(depth int) int {
	c.n++
	if depth == 0 {
		return c.n
	}
	return c.peers[0].Eval(depth - 1)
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
	fmt.Println(b.Eval(1), b.Eval(3))

	nodes := []Node{Leaf(1), nil}
	nodes[1] = &Branch{kids: nodes}
	fmt.Println(nodes[1].Eval(4))

	rules := Rules{}
	rules["loop"] = Ref{rules, "loop"}
	fmt.Println(rules["loop"].Eval(5))

	registry = []Node{Countdown{1}, Countdown{0}}
	fmt.Println(lookup(0).Eval(6))

	c := &Counter{}
	c.peers = []Node{c}
	fmt.Println(c.Eval(3), c.n)
}
