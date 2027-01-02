package main

import "fmt"

type stack struct{ items []int }

type holder struct{ in *stack }

type numbers []int

type named struct{ items numbers }

var global []int

func (s *stack) push(n int)             { s.items = append(s.items, n) }
func (s *stack) pushAll(more []int)     { s.items = append(s.items, more...) }
func (s *stack) double()                { s.items = append(s.items, s.items...) }
func (h *holder) push(a, b int)         { h.in.items = append(h.in.items, a, b) }
func (n *named) push(x int)             { n.items = append(n.items, x) }
func element(s *stack, xs []int, i int) { s.items = append(s.items, xs[i]) }
func text(b *[]byte, s string)          { *b = append(*b, s...) }
func other(to, from *stack, n int)      { to.items = append(from.items, n) }

func try(name string, f func()) {
	defer func() { fmt.Println(name, recover()) }()
	f()
}

func main() {
	s := &stack{}
	s.pushAll(nil)
	fmt.Println(s.items == nil)
	for i := range 20 {
		s.push(i)
		fmt.Print(cap(s.items), " ")
	}
	fmt.Println()
	s.pushAll([]int{7, 8})
	s.double()
	old := s.items
	s.push(100)
	fmt.Println(len(old), cap(old), len(s.items), cap(s.items), s.items)
	(&holder{in: s}).push(1, 2)
	fmt.Println(len(s.items))

	shared := make([]int, 2, 10)
	one, two := &stack{shared}, &stack{shared}
	one.push(1)
	two.push(2)
	fmt.Println(one.items, two.items, shared, shared[:3])
	other(one, two, 9)
	fmt.Println(one.items, two.items)

	n := &named{}
	n.push(5)
	fmt.Println(n.items)

	var b []byte
	text(&b, "")
	fmt.Println(b == nil)
	text(&b, "hello")
	text(&b, "")
	fmt.Println(string(b), len(b), cap(b))

	global = append(global, 3)
	captured := global
	grow := func() { captured = append(captured, 4) }
	grow()
	fmt.Println(global, captured)

	try("nil receiver:", func() { var none *stack; none.push(1) })
	try("nil receiver, nothing to add:", func() { var none *stack; none.pushAll(nil) })
	try("nil receiver, operand in range:", func() { var none *stack; element(none, captured, 0) })
	try("operand out of range:", func() { element(&stack{}, captured, 5) })
	try("nil pointer inside:", func() { (&holder{}).push(1, 2) })
	try("nil bytes:", func() { text(nil, "x") })
}
