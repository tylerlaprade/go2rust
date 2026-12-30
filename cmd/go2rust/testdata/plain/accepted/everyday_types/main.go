package main

import "fmt"

type HTTP struct {
	URL  string
	port int
}

type Point struct{ X, Y float64 }

type empty struct{}

type Celsius float64

type Weekday int

const (
	Sunday Weekday = iota
	Monday
	tuesday
)

type counter struct{ n int }

func NewCounter() counter { return counter{n: 0} }

func (c counter) next() counter { return counter{c.n + 1} }

func (c counter) add(m int) counter { return counter{n: c.n + m} }

func (c counter) isZero() bool { return c.n == 0 }

func (c counter) to_text() string { return fmt.Sprintf("%d", c.n) }

func (c counter) String() string { return "counter" }

func (c counter) into() int { return c.n }

func (c counter) as_number() int { return c.n }

func (c counter) from() int { return c.n }

func (c counter) not() bool { return c.n != 0 }

func (c counter) length() int { return c.n }

func (c counter) eq(d counter) bool { return c.n == d.n }

func (p Point) Scale(by float64) Point {
	p.X *= by
	p.Y = p.Y * by
	return p
}

type label struct{ text string }

func (l label) is_empty() bool { return l.text == "" }

func (l label) to_short() string { return l.text }

func (l label) as_text() string { return l.text }

func (l label) into_text() string { return l.text }

func (l label) from_text(s string) label { return label{s + l.text} }

func many(a, b, c, d, e, f, g, h int) int { return a + b + c + d + e + f + g + h }

func pair() (first, second int) {
	first = 1
	second = 2
	return
}

func main() {
	h := HTTP{URL: "x", port: 80}
	h.port = 443
	fmt.Println(h.URL, h.port)
	p := Point{1, 2}
	p = p.Scale(2)
	fmt.Println(p.X == 2, p == Point{2, 4}, empty{} == empty{})
	fmt.Println(float64(Celsius(1.5)) > 1, int(Monday), int(Sunday+tuesday))
	c := NewCounter().next().add(4)
	fmt.Println(c.isZero(), c.to_text(), c.String(), c.into(), c.as_number(), c.from(), c.not(), c.length(), c.eq(c))
	a, b := pair()
	for _, each := range [2]counter{c, c} {
		each.n = 3
	}
	for i, each := range []label{{"b"}, {"c"}} {
		each.text += "d"
		fmt.Println(i)
	}
	fmt.Println(many(1, 2, 3, 4, 5, 6, 7, 8), a, b)
	l := label{"a"}.from_text("b")
	fmt.Println(l.is_empty(), l.to_short(), l.as_text(), l.into_text())
	var zero counter
	zero.n = 4
	fmt.Println(zero.n)
}
