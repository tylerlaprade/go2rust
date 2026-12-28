package main

import (
	"fmt"
	"strings"
)

// Stack is a list of items, last in, first out.
type Stack[T any] struct {
	items []T
}

// Push adds an item.
func (s *Stack[T]) Push(item T) {
	s.items = append(s.items, item)
} // end of Push

// Pop takes the last item off.
func (s *Stack[T]) Pop() (item T, ok bool) {
	if len(s.items) == 0 {
		return item, false
	}
	item = s.items[len(s.items)-1]
	s.items = s.items[:len(s.items)-1]
	return item, true
}

func (s Stack[Item]) Each(show func(Item)) {
	for _, item := range s.items {
		show(item)
	}
}

func (s Stack[_]) Len() int { return len(s.items) }

func (s Stack[_]) _() {}

func (s Stack[_]) Empty() bool { return s.Len() == 0 }

type Pair[K comparable, V any] struct {
	Key   K
	Value V
}

func (p Pair[K, V]) Swap() Pair2[V, K] { return Pair2[V, K]{p.Value, p.Key} }

func (p Pair[V, K]) Names() string { return fmt.Sprintf("%T %T", p.Key, p.Value) }

type Pair2[K, V any] struct {
	Key   K
	Value V
}

type Celsius float64

func (c Celsius) String() string { return fmt.Sprintf("%.1f°C", float64(c)) }

const boiling Celsius = 100

func (c Celsius) Boils() bool { return c >= boiling }

// Words between two methods of one type belong to the second.

func (c *Celsius) Warm(by Celsius) { *c += by }

type Names []string

func (n Names) Len() int { return len(n) }

type Table map[string]Celsius

func (t Table) Len() int { return len(t) }

func (n Names) Join() string { return strings.Join(n, "+") }

func (t Table) Where(limit Celsius) (found int) {
	defer func() {
		if r := recover(); r != nil {
			found = -1
		}
	}()
	for _, c := range t {
		if c > limit {
			found++
		}
	}
	if found == 0 {
		panic("none")
	}
	return
}

type hidden struct{ Names }

func (hidden) Len() int { return 42 }

func (h hidden) both() (int, int) { return h.Len(), h.Names.Len() }

func main() {
	var s Stack[string]
	s.Push("one")
	s.Push("two")
	s.Each(func(item string) { fmt.Print(item, " ") })
	last, ok := s.Pop()
	fmt.Println(last, ok, s.Len(), s.Empty())

	p := Pair[string, int]{"a", 1}
	fmt.Println(p.Swap(), p.Names())

	c := Celsius(99.5)
	fmt.Println(c, c.Boils())
	c.Warm(1)
	fmt.Println(c, c.Boils())

	n := Names{"x", "y"}
	t := Table{"kettle": 100, "tap": 12}
	fmt.Println(n.Len(), n.Join(), t.Len(), t.Where(50), t.Where(500))
	fmt.Println(hidden{n}.both())

	var none *Stack[int]
	defer func() { fmt.Println(recover()) }()
	none.Push(1)
}
