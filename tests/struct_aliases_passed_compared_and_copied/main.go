package main

import "fmt"

type Point struct{ X, Y int }

type Polar = struct{ R, Theta float64 }

type Seg = struct {
	From, To Point
	Label    string
}

type Shape struct {
	Center Polar
	Edges  []Seg
}

var origin Polar

func scale(p Polar, k float64) Polar { return Polar{p.R * k, p.Theta} }

func grow(p *Polar) { p.R++ }

func longest(segs []Seg) (Seg, bool) {
	var best Seg
	found := false
	for _, s := range segs {
		if !found || s.To.X-s.From.X > best.To.X-best.From.X {
			best = s
			found = true
		}
	}
	return best, found
}

func main() {
	a := Polar{R: 1}
	b := scale(a, 2)
	fmt.Println(b, a == b, a == Polar{R: 1}, origin == Polar{}, b != a)
	grow(&a)
	c := a
	c.Theta = 3
	fmt.Println(a, c)

	sh := Shape{Center: Polar{1, 2}, Edges: []Seg{{Point{0, 0}, Point{3, 0}, "a"}, {From: Point{1, 1}, To: Point{9, 1}}}}
	sh2 := sh
	sh2.Center.R = 7
	fmt.Println(sh.Center, sh2.Center, sh.Center == Polar{1, 2})
	s, ok := longest(sh.Edges)
	fmt.Println(s, ok, s == sh.Edges[1])
	counts := map[Seg]int{}
	for _, e := range append(sh.Edges, sh.Edges[0]) {
		counts[e]++
	}
	fmt.Println(counts[sh.Edges[0]], counts[Seg{Point{1, 1}, Point{9, 1}, ""}], len(counts))
}
