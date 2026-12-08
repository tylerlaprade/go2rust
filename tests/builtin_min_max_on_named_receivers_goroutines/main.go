package main

import (
	"fmt"
	"sync"
)

type Celsius float64
type Level int

func (c Celsius) Clamp(lo, hi Celsius) Celsius { return max(lo, min(c, hi)) }
func (l Level) Cap() Level                     { return min(l*2, 10, l+3) }

func main() {
	temps := []Celsius{-30, 12.5, 99, 150}
	levels := []Level{1, 4, 9, 20}
	clamped := make([]Celsius, len(temps))
	capped := make([]Level, len(levels))
	var wg sync.WaitGroup
	for i := range temps {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			clamped[i] = temps[i].Clamp(-10, 100)
			capped[i] = levels[i].Cap()
		}(i)
	}
	wg.Wait()
	fmt.Println(clamped, capped)
	hottest := make(chan Celsius)
	go func() {
		best := temps[0]
		for _, t := range temps[1:] {
			best = max(best, t)
		}
		hottest <- best
	}()
	fmt.Println(<-hottest)
}
