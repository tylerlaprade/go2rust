package main

import (
	"fmt"
	"sync"

	"example.com/otherpkgaliasgo/shape"
)

func main() {
	fmt.Printf("%+v %v\n", shape.Polar{R: 1}, shape.Polar{2, 0.5})
	p := shape.Polar{R: 2}
	results := make(chan shape.Polar, 1)
	go func() { results <- shape.FromXY(3, 4) }()
	q := <-results
	fmt.Printf("%.1f %.1f %.3f\n", p.R, q.R, q.Theta)
	p.Theta = 1.5
	fmt.Println(p, shape.Polar{Theta: 3})

	var ps []shape.Polar
	var mu sync.Mutex
	var wg sync.WaitGroup
	for _, x := range []shape.Polar{p, q, {R: 7}} {
		wg.Add(1)
		go func() {
			defer wg.Done()
			mu.Lock()
			defer mu.Unlock()
			ps = append(ps, x)
		}()
		wg.Wait()
	}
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
