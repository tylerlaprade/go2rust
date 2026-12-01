package main

import "fmt"

type Shape interface{ Area() int }

type sq struct{ n int }

func (s sq) Area() int { return s.n * s.n }

type circle struct{ r int }

func (c *circle) Area() int { return 3 * c.r * c.r }

type holder struct{ s Shape }

func set(p *Shape, s Shape) { *p = s }

func describe(s Shape) string {
	if s == nil {
		return "nil"
	}
	return fmt.Sprint(s.Area())
}

// *p = v with p a pointer to an interface variable stores v's value in
// the variable (#554).
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	var a Shape = sq{1}
	b := Shape(sq{2})
	p := &a
	*p = b
	b = sq{9}
	fmt.Println(describe(a), describe(*p), describe(b))

	*p = sq{3}
	fmt.Println(describe(a))

	c := &circle{1}
	*p = c
	c.r = 2
	fmt.Println(describe(a))

	*p = nil
	fmt.Println(describe(a), a == nil)

	set(&a, sq{4})
	fmt.Println(describe(a))

	h := holder{s: sq{5}}
	q := &h.s
	*q = a
	fmt.Println(describe(h.s), h.s == a)
}
