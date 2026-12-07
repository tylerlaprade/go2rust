// A pointer method of a defined slice, map, array or number type that
// returns its receiver, func (p *Path) Add(x int) *Path { ...; return p }:
// the result is the caller's pointer, so p.Add(1).Add(2) appends both to p,
// and a method called on the result writes the same variable.
package main

import (
	"container/heap"
	"fmt"
)

type Path []int

func (p *Path) Add(x int) *Path {
	*p = append(*p, x)
	return p
}

type Names map[string]int

func (n *Names) Set(k string) *Names {
	if *n == nil {
		*n = Names{}
	}
	(*n)[k] = len(*n)
	return n
}

type Score int

func (s *Score) Plus(d int) *Score {
	*s += Score(d)
	return s
}

type Grid [3]int

func (g *Grid) Mark(i int) *Grid {
	g[i]++
	return g
}

type MinHeap []int

func (h MinHeap) Len() int           { return len(h) }
func (h MinHeap) Less(i, j int) bool { return h[i] < h[j] }
func (h MinHeap) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *MinHeap) Push(x any)        { *h = append(*h, x.(int)) }
func (h *MinHeap) Pop() any {
	old := *h
	v := old[len(old)-1]
	*h = old[:len(old)-1]
	return v
}

func (h *MinHeap) PushAll(xs ...int) *MinHeap {
	for _, x := range xs {
		heap.Push(h, x)
	}
	return h
}

func main() {
	var p Path
	p.Add(1).Add(2).Add(3)
	q := &p
	r := q.Add(4)
	r.Add(5)
	fmt.Println(p, len(p), *r)

	var n Names
	n.Set("a").Set("b").Set("c")
	fmt.Println(len(n), n)

	var s Score
	s.Plus(2).Plus(3)
	fmt.Println(s)

	var g Grid
	g.Mark(0).Mark(2).Mark(0)
	fmt.Println(g)

	h := &MinHeap{}
	h.PushAll(5, 1, 4).PushAll(2, 3)
	var out []int
	for h.Len() > 0 {
		out = append(out, heap.Pop(h).(int))
	}
	fmt.Println(out)
}
