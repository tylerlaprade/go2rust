package main

import "fmt"

type stack struct {
	items []string
}

func (s *stack) pop() string {
	top := s.items[len(s.items)-1]
	s.items = s.items[:len(s.items)-1]
	return top
}

type counter struct {
	n int
}

func (c *counter) next() int {
	c.n++
	return c.n
}

func main() {
	x := make([]int, 1, 1)
	grow := func() int { x = make([]int, 3, 5); return 2 }
	a, b, c := cap(x), grow(), cap(x)
	fmt.Println(a, b, c)

	n := 1
	bump := func() int { n = 3; return 2 }
	s1, mid, s2 := make([]int, n), bump(), make([]int, n)
	fmt.Println(len(s1), mid, len(s2))

	f := 1.5
	setF := func() int { f = 4; return 0 }
	z1, _, z2 := complex(f, 0), setF(), complex(f, 1)
	fmt.Println(z1, z2)

	st := &stack{items: []string{"a", "b", "c"}}
	depth, top, after := len(st.items), st.pop(), len(st.items)
	fmt.Println(depth, top, after, st.items)

	// Calls, builtins included, run left to right; a bare variable read is
	// not ordered against them, so each read here is a call.
	ctr := &counter{}
	first, second, third := ctr.next(), ctr.next(), ctr.next()
	fmt.Println(first, second, third, ctr.n)
}
