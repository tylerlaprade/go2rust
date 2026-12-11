package main

import "fmt"

type Getter[T any] interface{ Get() T }

type Box struct{ v int }

func (b Box) Get() int { return b.v }

type Point struct{ X int }

func (p *Point) Scale(k int) (*Point, error) { return &Point{p.X * k}, nil }

// A constraint whose method mentions the function's type parameter.
type scaler[P any] interface {
	*Point
	Scale(int) (P, error)
}

func double[P any, S scaler[P]](s S) P {
	p, _ := s.Scale(2)
	return p
}

func get[T any](g Getter[T]) T { return g.Get() }

type Lener[T any] interface{ Len(T) int }
type strLen struct{}

func (strLen) Len(s string) int { return len(s) }

func use[T any](l Lener[T], x T) int { return l.Len(x) }

func main() {
	var g Getter[int] = Box{7}
	fmt.Println(g.Get(), get[int](Box{8}))
	fmt.Println(double[*Point](&Point{3}).X)
	fmt.Println(use[string](strLen{}, "four"))
}
