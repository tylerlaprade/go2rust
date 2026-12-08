package main

import (
	"fmt"
	"sync"
)

// Methods of defined scalar types that read their receiver twice in one
// expression, run on goroutines.
type Sq float64
type Flag bool
type Count int

func (s Sq) Area() float64        { return float64(s * s) }
func (s Sq) InUnit() bool         { return s >= 0 && s <= 1 && s == s }
func (f Flag) Both() bool         { return bool(f && f) }
func (f Flag) Not() Flag          { return !f }
func (f Flag) Either(g Flag) bool { return bool(f || g || f) }
func (c Count) Sq() int           { return int(c * c) }

func main() {
	var wg sync.WaitGroup
	areas := make([]float64, 4)
	units := make([]bool, 4)
	for i := range areas {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			s := Sq(float64(i) / 2)
			areas[i] = s.Area()
			units[i] = s.InUnit()
		}(i)
	}
	wg.Wait()
	fmt.Println(areas, units)
	results := make(chan string, 2)
	for _, f := range []Flag{true, false} {
		go func(f Flag) {
			results <- fmt.Sprint(f, f.Both(), f.Not(), f.Either(false), Count(5).Sq())
		}(f)
	}
	a, b := <-results, <-results
	if a > b {
		a, b = b, a
	}
	fmt.Println(a)
	fmt.Println(b)
}
