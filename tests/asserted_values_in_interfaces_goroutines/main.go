// A value asserted out of one interface, x.(T) for a concrete T, goes into
// another interface T implements as T's value.
package main

import (
	"fmt"
	"sync"
)

type Shape interface{ Area() float64 }

type Labeler interface{ Label() string }

type Square struct {
	Name string
	Side float64
}

func (s Square) Area() float64  { return s.Side * s.Side }
func (s Square) Label() string  { return "[" + s.Name + "]" }
func (c Celsius) Area() float64 { return 0 }
func (c Celsius) Label() string { return fmt.Sprint(float64(c), "C") }
func (w Word) Label() string    { return "'" + string(w) + "'" }
func (w Word) Area() float64    { return float64(len(w)) }
func (n Count) Label() string   { return fmt.Sprint("#", int(n)) }
func (n Count) Area() float64   { return float64(n) }

type Celsius float64
type Word string
type Count int

func main() {
	shapes := []Shape{Square{"big", 3}, Celsius(21.5), Word("hi"), Count(4)}
	var labels []Labeler
	for _, sh := range shapes {
		switch sh.(type) {
		case Square:
			var l Labeler = sh.(Square)
			labels = append(labels, l)
		case Celsius:
			labels = append(labels, Labeler(sh.(Celsius)))
		case Word:
			labels = append(labels, sh.(Word))
		case Count:
			l := []Labeler{sh.(Count)}
			labels = append(labels, l...)
		}
	}
	for _, l := range labels {
		fmt.Print(l.Label(), " ")
	}
	fmt.Println()
	sq := shapes[0].(Square)
	sq.Name = "changed"
	var l Labeler = shapes[0].(Square)
	fmt.Println(l.Label(), sq.Label())

	var wg sync.WaitGroup
	out := make([]Labeler, len(shapes))
	for i, sh := range shapes {
		wg.Add(1)
		go func() {
			defer wg.Done()
			if s, ok := sh.(Square); ok {
				out[i] = s
			} else {
				out[i] = sh.(Labeler)
			}
		}()
	}
	wg.Wait()
	for _, o := range out {
		fmt.Print(o.Label(), " ")
	}
	fmt.Println()
}
