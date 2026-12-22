package main

import (
	"fmt"
	"math"
	"sort"
)

type Shape interface {
	// Area is in square units.
	Area() float64
	Perimeter() float64 // the length of the outline
}

/*
Named is a shape that can describe itself.
*/
type Named interface {
	Shape
	fmt.Stringer
}

type Point struct{ X, Y float64 }

type Circle struct {
	Center Point
	Radius float64
}

func (c Circle) Area() float64      { return math.Pi * c.Radius * c.Radius }
func (c Circle) Perimeter() float64 { return 2 * math.Pi * c.Radius }
func (c Circle) String() string     { return fmt.Sprintf("circle of radius %g", c.Radius) }

type Rectangle struct {
	Min, Max Point
}

func (r Rectangle) Width() float64     { return r.Max.X - r.Min.X }
func (r Rectangle) Height() float64    { return r.Max.Y - r.Min.Y }
func (r Rectangle) Area() float64      { return r.Width() * r.Height() }
func (r Rectangle) Perimeter() float64 { return 2 * (r.Width() + r.Height()) }

type Square struct {
	Rectangle
	Label string
}

func NewSquare(label string, side float64) *Square {
	return &Square{Rectangle{Max: Point{side, side}}, label}
}

func (s *Square) String() string { return "square " + s.Label }

func (s *Square) Scale(factor float64) {
	s.Max.X *= factor
	s.Max.Y *= factor
}

func describe(shape Shape) string {
	switch s := shape.(type) {
	case nil:
		return "nothing"
	case Circle:
		return fmt.Sprintf("round, center %v", s.Center)
	case *Square:
		return fmt.Sprintf("%s, side %.1f", s, s.Width())
	case Named:
		return "named " + s.String()
	default:
		return fmt.Sprintf("%T", s)
	}
}

func largest(shapes ...Shape) (best Shape, area float64) {
	for _, s := range shapes {
		if a := s.Area(); a > area {
			best, area = s, a
		}
	}
	return
}

func main() {
	square := NewSquare("B", 2)
	shapes := []Shape{
		Circle{Center: Point{1, 1}, Radius: 1.5},
		square,
		Rectangle{Max: Point{X: 4, Y: 0.5}},
	}
	square.Scale(1.5)

	sort.Slice(shapes, func(i, j int) bool {
		return shapes[i].Area() < shapes[j].Area()
	})
	for _, s := range shapes {
		fmt.Printf("%6.2f %6.2f  %s\n", s.Area(), s.Perimeter(), describe(s))
	}

	best, area := largest(shapes...)
	fmt.Printf("largest: %v (%.2f)\n", best, area)
	if _, ok := best.(fmt.Stringer); ok {
		fmt.Println("the largest has a name")
	}
	fmt.Println(describe(nil))
}
