package main

import "fmt"

const (
	base     = 36
	next     = 7
	p        = 2
	v        = 3
	value    = 5
	root     = 11
	c        = 13
	s        = 17
	r        = 19
	f        = 23
	methods  = 29
	actual   = 31
	receiver = 37
	a0       = 41
	a1       = 43
)

var (
	v_    = 47
	t1    = 53
	place = 59
)

type inner struct{ width, height int }

func (i inner) Area() int { return i.width * i.height }

func (i *inner) Grow(by, times int) { i.width += by * times }

type outer struct {
	inner
	cells [4]int
	link  *outer
	name  string
}

type growing interface {
	Area() int
	Grow(by, times int)
}

type number int

func (n number) String() string { return fmt.Sprint("number ", int(n)+c+s) }

type both[T any] struct{ First, Second T }

func (b both[T]) List() []T { return []T{b.First, b.Second} }

func (o *outer) copyWidth(v inner)        { o.width = v.width }
func (o *outer) setWidth(v int)           { o.width = v }
func (o *outer) setCell(p, v int)         { o.cells[p] = v }
func (r *outer) setHeight(f, s int)       { r.height = f - s }
func (s *outer) rename(value, c string)   { s.name = value + c }
func (f *outer) add(base, next, a0 int)   { f.height += base + next + a0 }
func (c *outer) grow(methods func(r int)) { methods(c.width) }

func build() *outer {
	o := &outer{name: "first"}
	o.width = base
	o.height = next
	o.cells[p] = v
	o.link = &outer{name: "second"}
	o.link.width = value
	o.link.height = root
	o.link.cells[v] = v_ + t1 + place
	return o
}

func main() {
	o := build()
	o.Grow(p, v)
	width := &o.link.width
	*width += base
	cell := &o.cells[p]
	*cell += next
	fmt.Println(o.Area(), o.link.Area(), o.cells, o.link.cells, o.name, o.link.name, *width, *cell)

	var shape growing = o.link
	shape.Grow(r, f)
	grow := shape.Grow
	grow(a0, a1)
	fmt.Println(shape.Area(), number(methods), both[int]{actual, receiver}.List())

	o.copyWidth(inner{width: 61})
	fmt.Println(o.width)
	o.setWidth(67)
	o.setCell(1, 71)
	o.setHeight(79, 73)
	o.rename("third", " name")
	o.add(83, 89, 97)
	o.grow(func(r int) { o.cells[0] = r })
	fmt.Println(o.width, o.height, o.cells, o.name)
}
