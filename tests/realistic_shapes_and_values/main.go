package main

import (
	"fmt"
	"math"
	"sort"
	"strings"
)

type Number interface {
	~int | ~int64 | ~float64
}

func Sum[T Number](xs []T) T {
	var s T
	for _, x := range xs {
		s += x
	}
	return s
}

func MapSlice[T, U any](xs []T, f func(T) U) []U {
	out := make([]U, 0, len(xs))
	for _, x := range xs {
		out = append(out, f(x))
	}
	return out
}

type Point struct{ X, Y float64 }

func (p Point) Add(q Point) Point { return Point{p.X + q.X, p.Y + q.Y} }
func (p Point) String() string    { return fmt.Sprintf("(%.1f,%.1f)", p.X, p.Y) }

type Shape interface {
	Area() float64
	Perimeter() float64
}

type Named struct{ Name string }

func (n Named) Label() string { return "shape " + n.Name }

type Circle struct {
	Named
	Center Point
	R      float64
}

type Rect struct {
	Named
	Min, Max Point
}

type Square struct {
	Rect
}

func (c Circle) Area() float64      { return math.Pi * c.R * c.R }
func (c Circle) Perimeter() float64 { return 2 * math.Pi * c.R }
func (r Rect) Area() float64        { return (r.Max.X - r.Min.X) * (r.Max.Y - r.Min.Y) }
func (r Rect) Perimeter() float64   { return 2 * ((r.Max.X - r.Min.X) + (r.Max.Y - r.Min.Y)) }
func (s Square) Label() string      { return "square " + s.Name }

type Labeler interface{ Label() string }

type Grid [3][3]int

func (g Grid) Transposed() Grid {
	var t Grid
	for i := range g {
		for j := range g[i] {
			t[j][i] = g[i][j]
		}
	}
	return t
}

func describe(v any) string {
	switch s := v.(type) {
	case nil:
		return "nothing"
	case Square:
		return fmt.Sprintf("%s side %.0f", s.Label(), s.Max.X-s.Min.X)
	case Shape:
		l := ""
		if lb, ok := v.(Labeler); ok {
			l = lb.Label() + " "
		}
		return fmt.Sprintf("%sarea %.2f", l, s.Area())
	case fmt.Stringer:
		return "stringer " + s.String()
	case int, int64:
		return fmt.Sprintf("integer %v", s)
	default:
		return fmt.Sprintf("other %T", s)
	}
}

func main() {
	shapes := []Shape{
		Circle{Named{"c1"}, Point{0, 0}, 1},
		Rect{Named{"r1"}, Point{0, 0}, Point{2, 3}},
		Square{Rect{Named{"s1"}, Point{1, 1}, Point{3, 3}}},
	}
	areas := MapSlice(shapes, func(s Shape) float64 { return math.Round(s.Area()*100) / 100 })
	fmt.Println(areas, Sum(areas) > 12, Sum([]int{1, 2, 3}))
	sort.Slice(shapes, func(i, j int) bool { return shapes[i].Perimeter() < shapes[j].Perimeter() })
	for _, s := range shapes {
		fmt.Println(describe(s))
	}
	for _, v := range []any{nil, Point{1, 2}, 7, int64(8), "str", 2.5} {
		fmt.Println(describe(v))
	}

	// Values are copied: arrays, structs and structs in maps.
	g := Grid{{1, 2, 3}, {4, 5, 6}, {7, 8, 9}}
	t := g.Transposed()
	g2 := g
	g2[0][0] = 100
	fmt.Println(g[0], t[0], g2[0], g == t.Transposed())

	visits := map[Point]int{}
	path := []Point{{0, 0}, {1, 0}, {0, 0}, {1, 1}, {0, 0}}
	pos := Point{}
	for _, p := range path {
		visits[p]++
		pos = pos.Add(p)
	}
	keys := make([]Point, 0, len(visits))
	for k := range visits {
		keys = append(keys, k)
	}
	sort.Slice(keys, func(i, j int) bool {
		if keys[i].X != keys[j].X {
			return keys[i].X < keys[j].X
		}
		return keys[i].Y < keys[j].Y
	})
	var parts []string
	for _, k := range keys {
		parts = append(parts, fmt.Sprintf("%v=%d", k, visits[k]))
	}
	fmt.Println(strings.Join(parts, " "), pos)

	byName := map[string]Rect{"a": {Named{"a"}, Point{}, Point{1, 1}}}
	r := byName["a"]
	r.Max.X = 5
	fmt.Println(byName["a"].Max, r.Max, byName["a"].Area(), r.Area())
	sq := Square{Rect{Named{"q"}, Point{}, Point{2, 2}}}
	var lb Labeler = sq
	var lb2 Labeler = sq.Rect
	fmt.Println(lb.Label(), lb2.Label(), sq.Named.Label(), sq == Square{Rect{Named{"q"}, Point{}, Point{2, 2}}})
}
