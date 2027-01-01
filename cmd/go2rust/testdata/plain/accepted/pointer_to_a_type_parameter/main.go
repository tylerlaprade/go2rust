package main

import "fmt"

type spot struct {
	row, column int
	seen        bool
	from        *spot
}

type word struct {
	text string
	n    int
}

type pile[T any] struct {
	all []T
}

func newPile[T any]() *pile[T] { return &pile[T]{all: make([]T, 0)} }

func (p *pile[T]) push(x *T) { p.all = append(p.all, *x) }

func (p *pile[T]) pop() (*T, bool) {
	var x T
	if len(p.all) == 0 {
		return &x, false
	}
	x = p.all[len(p.all)-1]
	p.all = p.all[:len(p.all)-1]
	return &x, true
}

func (p *pile[T]) first() *T {
	if len(p.all) == 0 {
		return nil
	}
	x := p.all[0]
	return &x
}

func (p *pile[T]) move(to *pile[T]) {
	if x, ok := p.pop(); ok {
		to.push(x)
	}
}

func either[T any](a, b *T, first bool) *T {
	if first {
		return a
	}
	return b
}

func read[T any](p *T) T { return *p }

func same[T any](a, b *T) bool { return a == b }

func main() {
	start := spot{row: 1, column: 2}
	spots := newPile[spot]()
	spots.push(&start)
	start.row = 9
	current, ok := spots.pop()
	fmt.Println(current.row, current.column, ok, start.row)
	for i := 0; i < 3; i++ {
		next := &spot{row: i, from: current}
		next.seen = i > 1
		spots.push(next)
		next.row = 50
		popped, _ := spots.pop()
		popped.column = i + 7
		fmt.Println(popped.row, popped.column, popped.seen, next.row, next.column, popped.from.row)
		current = popped
	}
	length := 0
	for at := current; at != nil; at = at.from {
		length++
	}
	fmt.Println(length)
	empty, ok := spots.pop()
	fmt.Println(empty.row, empty.from == nil, ok)

	words := newPile[word]()
	fmt.Println(words.first() == nil)
	words.push(&word{"a", 1})
	words.push(&word{text: "b"})
	first := words.first()
	first.text += "!"
	again := words.first()
	fmt.Println(first.text, again.text, len(words.all))
	more := newPile[word]()
	words.move(more)
	words.move(more)
	words.move(more)
	fmt.Println(len(words.all), len(more.all), more.first().text)

	a, b := &word{"x", 1}, &word{"x", 1}
	c := either(a, b, false)
	c.n = 5
	fmt.Println(a.n, b.n, same(b, c), same(a, c))
	d := read(c)
	d.n = 6
	fmt.Println(b.n, d.n, read(&d).n)
}
