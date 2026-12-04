// A method value whose method has a value receiver copies the receiver when
// it is made, and a deferred call or a go statement's call copies its
// receiver at the statement, as Go's spec says: p.M through a pointer,
// through an embedded pointer, or written (*p).M, copies the value p points
// at then, and later writes through p aren't seen.
package main

import (
	"fmt"
	"sync"
)

type Item struct {
	ID    int
	Title string
}

func (i Item) Label() string { return fmt.Sprintf("#%d %s", i.ID, i.Title) }

type Book struct {
	Item
	Pages int
}

func (b Book) Summary() string { return fmt.Sprintf("%s (%d)", b.Label(), b.Pages) }

func (b Book) Print(tag string) { fmt.Println(tag, b.Summary()) }

func (b *Book) Labeler() func() string { return b.Summary }

func (b *Book) Grow() {
	defer b.Print("deferred in method:")
	b.Pages++
}

type Shelf struct {
	*Book
	Name string
}

type Counter struct {
	n    int
	hits []int
}

func (c Counter) Report(wg *sync.WaitGroup, start chan bool, tag string) {
	defer wg.Done()
	<-start
	fmt.Println(tag, c.n)
}

func (c Counter) Bump() int {
	c.n++
	c.hits = append(c.hits, c.n)
	return c.n
}

type Temp float64

func (t Temp) String() string { return fmt.Sprintf("%.1fC", float64(t)) }

type Box[T any] struct{ v T }

func (b Box[T]) Get() T { return b.v }

type Vec [3]int

func (v Vec) Sum() int { return v[0] + v[1] + v[2] }

func newBook(id int) *Book { return &Book{Item{id, "fresh"}, 10} }

func show(f func() string) { fmt.Println("show:", f()) }

func main() {
	b := &Book{Item{1, "Dune"}, 412}
	label := b.Label
	summary := b.Summary
	star := (*b).Summary
	itemLabel := b.Item.Label
	labeler := b.Labeler()
	defer show(b.Summary)
	defer b.Print("deferred:")
	defer (*b).Print("deferred star:")
	s := Shelf{b, "top"}
	shelfLabel := s.Label
	defer s.Print("deferred shelf:")
	books := []*Book{b, newBook(2)}
	var fs []func() string
	for _, bk := range books {
		fs = append(fs, bk.Summary)
	}
	values := []Book{{Item{3, "SPQR"}, 608}}
	elem := &values[0]
	elemSummary := elem.Summary
	defer values[0].Print("deferred element:")
	m := map[string]*Book{"x": b}
	mapLabel := m["x"].Label

	b.Title = "Renamed"
	b.Pages = 1
	books[1].Pages = 9
	values[0].Pages = 0

	fmt.Println(label(), "|", summary(), "|", star(), "|", itemLabel(), "|", labeler(), "|", shelfLabel())
	for _, f := range fs {
		fmt.Println(f())
	}
	fmt.Println(elemSummary(), "|", mapLabel())

	c := Counter{n: 10}
	bump := c.Bump
	fmt.Println(bump(), bump(), c.n)
	p := &Counter{n: 1}
	pb := p.Bump
	p.n = 100
	fmt.Println(pb(), pb(), p.n)

	t := Temp(21.5)
	tp := &t
	str := tp.String
	t = 30
	fmt.Println(str(), tp.String())

	box := &Box[int]{1}
	get := box.Get
	box.v = 2
	vec := &Vec{1, 2, 3}
	sum := vec.Sum
	vec[0] = 100
	fmt.Println(get(), sum(), newBook(4).Summary())

	b.Grow()
	fmt.Println("after grow:", b.Summary())

	var wg sync.WaitGroup
	start := make(chan bool)
	q := &Counter{n: 7}
	wg.Add(1)
	go q.Report(&wg, start, "go pointer:")
	q.n = 8
	close(start)
	wg.Wait()
	start = make(chan bool)
	counters := []Counter{{n: 70}}
	wg.Add(1)
	go counters[0].Report(&wg, start, "go element:")
	counters[0].n = 80
	close(start)
	wg.Wait()
	results := make(chan string)
	run := b.Summary
	go func() { results <- run() }()
	b.Pages = 1000
	fmt.Println("goroutine:", <-results)
}
