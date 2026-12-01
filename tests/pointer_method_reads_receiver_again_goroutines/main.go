package main

import "fmt"

// A pointer method whose callback, argument or callee reads the receiver
// again while the method runs (#542).
type Machine struct {
	state   int
	onEnter map[int]func(from int)
	log     []string
}

func NewMachine() *Machine {
	m := &Machine{onEnter: map[int]func(int){}}
	m.onEnter[1] = func(from int) { m.log = append(m.log, fmt.Sprint("entered 1 from ", from)) }
	m.onEnter[2] = func(from int) { m.log = append(m.log, fmt.Sprint("entered 2 from ", from, " at ", m.state)) }
	return m
}

func (m *Machine) Fire(next int) {
	prev := m.state
	m.state = next
	if f, ok := m.onEnter[next]; ok {
		f(prev)
	}
}

type Tree struct {
	size  int
	nodes []*Node
}

type Node struct {
	tree *Tree
	val  int
}

func (t *Tree) Add(val int) {
	n := &Node{tree: t, val: val}
	t.nodes = append(t.nodes, n)
	n.attach()
}

// attach reaches the tree through the node while Tree.Add runs.
func (n *Node) attach() { n.tree.size++ }

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	m := NewMachine()
	m.Fire(1)
	m.Fire(m.state + 1)
	fmt.Println(m.state, m.log)

	// A Machine variable, not a pointer, whose callback reads it too.
	var v Machine
	v.onEnter = map[int]func(int){3: func(from int) { v.log = append(v.log, fmt.Sprint("entered 3 from ", from, " at ", v.state)) }}
	v.Fire(3)
	fmt.Println(v.state, v.log)

	t := &Tree{}
	t.Add(3)
	t.Add(4)
	fmt.Println(t.size, len(t.nodes), t.nodes[1].val, t.nodes[1].tree == t)
}
