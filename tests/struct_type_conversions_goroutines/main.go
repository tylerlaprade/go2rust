package main

import "fmt"

// A conversion between struct types with the same fields, or to a struct
// type defined over another, or to a value's own type, is a copy of the
// fields: of a variable, an element, a field, a pointer's target or a
// call's result. A slice field still shares its backing array.
type T struct{ X int }
type Celsius struct{ Deg float64 }
type Fahrenheit Celsius

type Point struct{ X, Y int }
type Vec struct{ X, Y int }

func (v Vec) Len2() int    { return v.X*v.X + v.Y*v.Y }
func (v *Vec) Scale(k int) { v.X *= k; v.Y *= k }

type Inner struct{ N []int }
type Base struct{ ID int }
type A struct {
	Base
	In   Inner
	Name string
}
type B struct {
	Base
	In   Inner
	Name string
}

type Holder struct{ P Point }

func origin() Point { return Point{7, 8} }

func toVec(p Point) Vec { return Vec(p) }

// The same program with a goroutine, so every value is behind a lock.
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	p := T{5}
	q := T(p)
	q.X++
	fmt.Println(q, p)
	c := Celsius{100}
	f := Fahrenheit(c)
	f.Deg = f.Deg*9/5 + 32
	fmt.Println(c, f)
	pt := Point{3, 4}
	v := Vec(pt)
	v.X = 6
	fmt.Println(pt, v, v.Len2(), Vec(pt).Len2())
	pts := []Point{{1, 1}}
	vs := []Vec{Vec(pts[0])}
	vs[0].Y = 9
	fmt.Println(pts, vs)

	fmt.Println(Vec(origin()), Vec(Point{1, 2}).Len2(), toVec(pt))
	h := Holder{P: Point{2, 3}}
	hv := Vec(h.P)
	hv.Scale(10)
	fmt.Println(h, hv)
	pp := &pts[0]
	dv := Vec(*pp)
	dv.X = 50
	fmt.Println(pts, dv)
	var w Vec
	w = Vec(pt)
	w.Y = -1
	fmt.Println(w, pt)

	a := A{Base{1}, Inner{[]int{1, 2}}, "a"}
	b := B(a)
	b.ID = 2
	b.Name = "b"
	b.In.N[0] = 100
	b.In.N = append(b.In.N, 3)
	fmt.Println(a, b)
	m := map[string]Vec{"k": Vec(pt)}
	fmt.Println(m)
}
