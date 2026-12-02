package main

import "fmt"

// A method with a pointer receiver that never reads its receiver, or that
// tests it for nil, runs for a nil pointer: called on the pointer, or
// through an interface that holds it. The same program with a goroutine, so
// every value is behind a lock.

type Marker struct{ n int }

func (*Marker) Kind() string { return "marker" }

func (m *Marker) Name(prefix string) string { return prefix + "-named" }

func (_ *Marker) Blank() int { return 7 }

type List struct {
	value int
	next  *List
}

func (l *List) Len() int {
	if l == nil {
		return 0
	}
	return 1 + l.next.Len()
}

type Kinded interface {
	Kind() string
	Name(prefix string) string
	Blank() int
}

type Lener interface{ Len() int }

type P = *Marker

// Two types whose names differ only by case.
type Tag struct{}
type tag struct{}

func (*Tag) Name() string { return "Tag" }
func (*tag) Name() string { return "tag" }

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	var m *Marker
	fmt.Println(m.Kind(), m.Name("a"), m.Blank())
	var k Kinded = m
	fmt.Println(k != nil, k.Kind(), k.Name("b"), k.Blank())

	var alias P
	fmt.Println(alias.Kind())
	var upper *Tag
	var lower *tag
	fmt.Println(upper.Name(), lower.Name())

	var l *List
	var ln Lener = l
	fmt.Println(l.Len(), ln.Len())
	l = &List{1, &List{2, nil}}
	ln = l
	fmt.Println(l.Len(), ln.Len())

	ms := [3]*Marker{}
	for _, each := range ms {
		fmt.Print(each.Kind(), " ")
	}
	fmt.Println()

	real := &Marker{n: 3}
	k = real
	fmt.Println(k.Kind(), real.n)
}
