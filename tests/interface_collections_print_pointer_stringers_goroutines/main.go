package main

// Slices and maps of the program's interfaces holding a *T whose String
// has a pointer receiver, or a value receiver, print through String, as a
// single value does.

import "fmt"

type Rect struct{ W, H float64 }

func (r *Rect) Area() float64  { return r.W * r.H }
func (r *Rect) String() string { return fmt.Sprintf("Rect %gx%g", r.W, r.H) }

type Circle struct{ R float64 }

func (c Circle) Area() float64  { return 3 * c.R * c.R }
func (c Circle) String() string { return fmt.Sprintf("Circle %g", c.R) }

type ShapeEmbed interface {
	Area() float64
	fmt.Stringer
}

type ShapeDirect interface {
	Area() float64
	String() string
}

type Plain interface{ Area() float64 }

func main() {
	a := []ShapeEmbed{&Rect{1, 1}, Circle{2}}
	b := []ShapeDirect{&Rect{1, 2}, Circle{3}}
	c := []fmt.Stringer{&Rect{2, 2}, Circle{4}}
	d := []Plain{&Rect{3, 3}, Circle{5}}
	fmt.Println(a)
	fmt.Println(b)
	fmt.Println(c)
	fmt.Println(d)
	fmt.Printf("%v %s\n", a, b)
	var one ShapeEmbed = &Rect{9, 9}
	fmt.Println(one, a[0])
	m := map[string]ShapeEmbed{"r": &Rect{1, 3}}
	fmt.Println(m)
	e := []Plain{&Circle{6}, Circle{7}}
	done := make(chan []Plain)
	go func() { done <- e }()
	fmt.Println(<-done, len(e))
}
