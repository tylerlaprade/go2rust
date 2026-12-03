package main

import "fmt"

// A function literal held in a local, and one called where it is written,
// takes a pointer to a slice element: writes through it change the element.
type P struct {
	X    int
	Tags []string
}

// The same program with a goroutine, so every value is behind a lock.
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	ps := []P{{1, nil}, {2, nil}, {3, nil}}
	bump := func(p *P, d int) {
		p.X += d
		p.Tags = append(p.Tags, fmt.Sprint("+", d))
	}
	for i := range ps {
		bump(&ps[i], 10*(i+1))
	}
	fmt.Println(ps)
	reset := func(p *P) { *p = P{X: -1} }
	reset(&ps[1])
	fmt.Println(ps)
	q := &ps[2]
	bump(q, 1)
	fmt.Println(ps[2], *q)
	func(p *P) { p.X *= 2 }(&ps[0])
	fmt.Println(ps[0])
}
