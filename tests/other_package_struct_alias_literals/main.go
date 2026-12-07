package main

import (
	"fmt"

	"example.com/otherpkgalias/shape"
)

func main() {
	fmt.Printf("%+v %v\n", shape.Polar{R: 1}, shape.Polar{2, 0.5})
	p := shape.Polar{R: 2}
	q := shape.FromXY(3, 4)
	fmt.Printf("%.1f %.1f %.3f\n", p.R, q.R, q.Theta)
	p.Theta = 1.5
	fmt.Println(p, shape.Polar{Theta: 3})

	var ps []shape.Polar
	ps = append(ps, p, q, shape.Polar{R: 7})
	total := 0.0
	for _, x := range ps {
		total += x.R
	}
	fmt.Println(len(ps), total, ps[2].R)

	entries := append(shape.Top(), shape.Entry{Name: "c", Hits: 5})
	best := entries[0]
	for _, e := range entries[1:] {
		if e.Hits > best.Hits {
			best = e
		}
	}
	fmt.Printf("%+v %d\n", best, len(entries))
}
