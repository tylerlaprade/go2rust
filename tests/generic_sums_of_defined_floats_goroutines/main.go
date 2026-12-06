// In a program with goroutines: t += x in a generic function over a defined float type, for x a range
// value: x is a newtype, not a Copy value, and the sum read it again after
// adding it, so a Total[Celsius] that also printed each value did not
// build.
package main

import (
	"fmt"
	"sync"
)

type Celsius float64

func (c Celsius) String() string { return fmt.Sprintf("%.1fC", float64(c)) }

type Meters int

func (m Meters) String() string { return fmt.Sprintf("%dm", int(m)) }

type Number interface {
	~int | ~float64
	String() string
}

func Total[N Number](xs ...N) (N, []string) {
	var t N
	var parts []string
	for _, x := range xs {
		t += x
		parts = append(parts, x.String())
	}
	return t, parts
}

func main() {
	c, cs := Total[Celsius](1.5, 2.25, -0.5)
	fmt.Println(c, cs)
	m, ms := Total(Meters(3), Meters(4))
	fmt.Println(m, ms)
	var avg Celsius
	temps := []Celsius{20, 22.5}
	for _, t := range temps {
		avg += t
		avg -= t / 2
	}
	fmt.Println(avg, temps)

	var wg sync.WaitGroup
	sums := make([]Celsius, 2)
	for i := range sums {
		wg.Add(1)
		go func() {
			defer wg.Done()
			sums[i], _ = Total(temps[i], temps[i])
		}()
	}
	wg.Wait()
	fmt.Println(sums)
}
