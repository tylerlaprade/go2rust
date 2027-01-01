package main

import "fmt"

type lamp struct {
	level int
	label string
}

type room struct {
	light *lamp
	size  int
}

func raise(l *lamp) int {
	l.level++
	l.label += "+"
	return l.level
}

func title(l *lamp) string {
	l.level += 10
	l.label = "<" + l.label + ">"
	return l.label
}

func tell(text string, l *lamp) int {
	l.label = "told"
	return len(text)
}

func both(a, b *lamp, text string) {
	a.level = b.level + 1
	b.label = text + a.label
	fmt.Println(a.level, b.level, a.label, text)
}

func (l lamp) copied() string {
	l.level = 100
	l.label += "?"
	return l.label
}

func (r *room) swap(other *lamp) *lamp {
	old := r.light
	r.light = other
	r.size++
	return old
}

func main() {
	p := &lamp{1, "a"}
	q := p
	fmt.Println(p.level, raise(q), p.level)
	fmt.Println(p.label, title(q), p.label)
	text := p.label + title(q) + p.label
	fmt.Println(text)
	p.label += title(q)
	p.level += raise(q)
	fmt.Println(p.label, q.level)
	fmt.Println(tell(p.label, q), p.label)
	both(p, q, p.label)
	fmt.Println(q.copied(), p.label, p.level)
	r := room{light: p}
	s := &r
	spare := &lamp{7, "spare"}
	old := s.swap(spare)
	old.label = "old"
	old.level = 3
	fmt.Println(r.light.label, r.size, old == p, r.light == spare, q.label, q.level)
	lamps := []*lamp{p, spare, &lamp{9, "last"}}
	lamps = append(lamps, q)
	for i, l := range lamps {
		l.level += i
		fmt.Println(l.label, l.level)
	}
	lamps[0].label = "first"
	fmt.Println(lamps[3].label, len(lamps), lamps[0] == lamps[3])
}
