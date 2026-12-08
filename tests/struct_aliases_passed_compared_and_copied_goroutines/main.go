package main

import (
	"fmt"
	"sync"
)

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

func scale(p Polar, k float64) Polar { return Polar{p.R * k, p.Theta} }

func grow(p *Polar) { p.R++ }

func main() {
	results := make([]Polar, 4)
	var wg sync.WaitGroup
	base := Polar{R: 1, Theta: 0.5}
	for i := range results {
		wg.Add(1)
		go func(i int, p Polar) {
			defer wg.Done()
			results[i] = scale(p, float64(i+1))
		}(i, base)
	}
	base.R = 100
	wg.Wait()
	fmt.Println(results, results[1] == Polar{2, 0.5}, base)

	sh := Shape{Center: Polar{1, 2}, Edges: []Seg{{Point{0, 0}, Point{3, 0}, "a"}, {From: Point{1, 1}, To: Point{9, 1}}}}
	segs := make(chan Seg)
	go func() {
		for _, e := range sh.Edges {
			segs <- e
		}
		close(segs)
	}()
	counts := map[Seg]int{}
	for e := range segs {
		counts[e]++
	}
	grow(&sh.Center)
	var mu sync.Mutex
	shared := Polar{}
	for i := 0; i < 3; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			mu.Lock()
			grow(&shared)
			mu.Unlock()
		}()
	}
	wg.Wait()
	fmt.Println(counts[sh.Edges[0]], len(counts), sh.Center, shared, shared == Polar{R: 3})
}
