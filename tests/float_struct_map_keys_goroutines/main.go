package main

import (
	"fmt"
	"math"
)

// A struct with a float field is a map key: -0 and +0 are one key, as ==
// says, and fields order the keys without Eq or Ord on floats (#349). A
// goroutine builds a map of them too.
type F struct{ x float64 }

type Outer struct {
	In   F
	Name string
}

type Reading struct {
	Station string
	Temp    float32
	Weight  float64
}

func main() {
	m := map[F]bool{}
	m[F{1.5}] = true
	fmt.Println(len(m), m[F{1.5}])

	n := map[struct{ y float64 }]int{}
	n[struct{ y float64 }{2}]++
	n[struct{ y float64 }{2}]++
	fmt.Println(n)

	zeros := map[F]string{}
	zeros[F{0}] = "plus"
	zeros[F{math.Copysign(0, -1)}] = "minus"
	fmt.Println(len(zeros), zeros[F{0}])

	nan := map[F]int{}
	nan[F{math.NaN()}] = 1
	nan[F{1}] = 2
	nan[F{-3}] = 3
	fmt.Println(len(nan), nan[F{1}], nan[F{-3}])

	readings := map[Reading]int{}
	readings[Reading{"a", 1.5, 2}] = 1
	readings[Reading{"a", 1.5, 3}] = 2
	readings[Reading{"b", -1, 2}] = 3
	readings[Reading{"a", 1.5, 2}] += 10
	delete(readings, Reading{"b", -1, 2})
	fmt.Println(len(readings), readings[Reading{"a", 1.5, 2}], readings[Reading{"a", 1.5, 3}])
	_, ok := readings[Reading{"b", -1, 2}]
	fmt.Println(ok, F{1.5} == F{1.5}, F{math.NaN()} == F{math.NaN()})

	nested := map[Outer]int{}
	nested[Outer{F{2.5}, "n"}] = 1
	nested[Outer{F{2.5}, "n"}]++
	nested[Outer{F{-2.5}, "n"}] = 5
	fmt.Println(len(nested), nested[Outer{F{2.5}, "n"}])

	done := make(chan map[F]int)
	go func() {
		shared := map[F]int{}
		shared[F{0.25}] = 4
		done <- shared
	}()
	got := <-done
	fmt.Println(got[F{0.25}], len(got))
}
