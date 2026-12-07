package main

import (
	"fmt"
	"sync"

	"example.com/localifacesgo/shapes"
)

type shape interface {
	Area() float64
	Label() string
}

type grower interface{ Grow() }

type holder struct {
	main shape
}

func main() {
	var s shape = shapes.Square{Side: 2}
	fmt.Println(s.Label(), s.Area())

	c := &shapes.Circle{R: 1}
	var g grower = c
	var wg sync.WaitGroup
	wg.Add(1)
	go func() {
		defer wg.Done()
		g.Grow()
	}()
	wg.Wait()
	s = c
	fmt.Println(s.Label(), s.Area())

	var h holder
	h.main = shapes.Square{Side: 3}
	all := make([]shape, 2)
	all[0] = h.main
	all[1] = &shapes.Circle{R: 2}
	byName := map[string]shape{}
	byName["sq"] = shapes.Square{Side: 1}
	results := make(chan shape, 1)
	go func() { results <- shapes.Square{Side: 4} }()
	extra := <-results
	total := extra.Area()
	for _, x := range all {
		total += x.Area()
	}
	fmt.Println(total, byName["sq"].Label(), len(byName))

	if _, ok := any(shapes.Square{}).(grower); !ok {
		fmt.Println("square cannot grow")
	}
}
