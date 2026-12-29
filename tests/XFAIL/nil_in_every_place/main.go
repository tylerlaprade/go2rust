package main

import (
	"errors"
	"fmt"
	"nil_in_every_place/hides"
	"unsafe"
)

type node struct {
	next  *node
	kids  []*node
	names map[string]*node
	then  func(*node) *node
	err   error
	any   any
	ch    chan error
}

type handler func(error) error
type list []int
type table map[string][]int
type box[T any] struct {
	value T
	next  *box[T]
	more  []T
}

type stack[T any] struct{ items []T }

func (s *stack[T]) push(v T, also ...T) { s.items = append(append(s.items, v), also...) }

var (
	first  *node
	second *node   = nil
	hook   handler = nil
	fails  error   = nil
)

func pick[T any](v T, others ...T) string { return fmt.Sprintf("%T %d", v, len(others)) }

func same[T comparable](a, b T) bool { return a == b }

func three(n int) (*node, error, []int) {
	if n == 0 {
		return nil, nil, nil
	}
	if n == 1 {
		return &node{}, errors.New("one"), []int{1}
	}
	return nil, errors.New("more"), nil
}

func deferred(n int) (p *node, err error) {
	defer func() {
		if recover() != nil {
			p, err = nil, errors.New("recovered")
		}
	}()
	if n == 0 {
		return nil, nil
	}
	if n == 1 {
		panic("one")
	}
	return &node{}, nil
}

func each(f func(func(*node, error) bool)) (*node, error) {
	for p, err := range f {
		if p == nil {
			return nil, err
		}
	}
	return nil, nil
}

func takes(p *node, s []int, m map[string]int, c chan int, f func(), e error, a any, u unsafe.Pointer, rest ...error) string {
	return fmt.Sprint(p == nil, s == nil, m == nil, c == nil, f == nil, e == nil, a == nil, u == nil, len(rest), rest)
}

func apply(h handler, e error) error {
	if h == nil {
		return nil
	}
	return h(e)
}

func jumps(n int) (last *node) {
	var p *node
again:
	var q []*node = nil
	q = append(q, p, nil)
	last = q[n%2]
	p = &node{}
	n--
	if n > 0 {
		goto again
	}
	return last
}

func main() {
	fmt.Println(first == nil, second == nil, hook == nil, fails == nil)
	for n := range 3 {
		p, err, s := three(n)
		fmt.Println(p == nil, err, s == nil)
		q, err := deferred(n)
		fmt.Println(q == nil, err)
	}
	fmt.Println(takes(nil, nil, nil, nil, nil, nil, nil, nil))
	fmt.Println(takes(nil, nil, nil, nil, nil, nil, nil, nil, nil))
	fmt.Println(takes(nil, nil, nil, nil, nil, nil, nil, nil, nil, errors.New("last"), nil))
	fmt.Println(pick[error](nil), pick[error](nil, nil, nil), pick(errors.New("x"), nil), pick[[]int](nil))
	fmt.Println(same(errors.New("a"), nil), same[error](nil, nil), same(first, nil))
	fmt.Println(apply(nil, nil), apply(func(e error) error { return e }, nil), apply(func(error) error { return errors.New("kept") }, nil))

	n := node{next: nil, kids: nil, names: nil, then: nil, err: nil, any: nil, ch: nil}
	unkeyed := node{nil, []*node{nil, nil}, map[string]*node{"a": nil}, nil, nil, nil, nil}
	fmt.Println(n.next == nil, n.kids == nil, n.names == nil, n.then == nil, n.err == nil, n.any == nil, n.ch == nil, len(unkeyed.kids), len(unkeyed.names))
	b := box[error]{value: nil, next: nil, more: nil}
	c := &box[*node]{nil, nil, []*node{nil}}
	b.value, c.next = nil, nil
	fmt.Println(b.value == nil, b.next == nil, b.more == nil, c.value == nil, len(c.more))
	fmt.Println(len([]error{nil, nil}), len([2][]int{nil, {1}}[1]), len(map[any]error{nil: nil}), []any{nil, 1, nil})

	n.next, n.err = &n, errors.New("set")
	n.next.next, n.err = nil, nil
	fmt.Println(n.next == nil, n.err)
	var p, q *node
	p, q = nil, &n
	p, q = q, nil
	fmt.Println(p == &n, q == nil)
	first = &n
	pp := &first
	*pp = nil
	fmt.Println(first == nil)

	m := map[any][]int{nil: nil, "a": {1}}
	m["b"] = nil
	m[nil] = append(m[nil], 5)
	delete(m, nil)
	fmt.Println(len(m), m["b"] == nil)
	t := table{"x": nil}
	t["x"], t["y"] = []int{1}, nil
	var l list = nil
	l = append(l, 1)
	l = nil
	fmt.Println(t, l == nil)

	ch := make(chan error, 3)
	ch <- nil
	ch <- errors.New("sent")
	select {
	case ch <- nil:
	default:
	}
	fmt.Println(<-ch, <-ch, <-ch)
	var s stack[error]
	s.push(nil)
	s.push(nil, nil, errors.New("pushed"))
	fmt.Println(s.items)
	fmt.Println(each(func(yield func(*node, error) bool) {
		_ = yield(&n, nil) && yield(nil, errors.New("from the range"))
	}))
	fmt.Println(jumps(3) == nil, jumps(2) != nil)
	func() {
		defer func() { fmt.Println(recover()) }()
		panic(nil)
	}()
	wrapped := any((*node)(nil))
	fmt.Println(wrapped == nil, wrapped == any((*node)(nil)), fmt.Sprintf("%T %v", wrapped, error(nil)))
	fmt.Println(hides.Sum(hides.Make(4)), hides.Local("a"))
}
