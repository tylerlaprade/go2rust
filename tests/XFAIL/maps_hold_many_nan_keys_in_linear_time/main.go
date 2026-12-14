package main

import (
	"fmt"
	"math"
)

// NaN is not equal to itself, so each NaN key is a new entry. gc hashes
// a NaN at random, so that a map of many of them still takes constant
// time for each insertion; one hash for every NaN would make each look
// at all the others.
func main() {
	m := map[float64]int{}
	c := map[complex128]bool{}
	nan := math.NaN()
	for i := 0; i < 100000; i++ {
		m[nan] = i
		c[complex(nan, 1)] = true
	}
	m[1.5] = 1
	fmt.Println(len(m), len(c), m[1.5])
	_, found := m[nan]
	fmt.Println(found)
	sum := 0
	for k, v := range m {
		if k != k {
			sum += v
		}
	}
	fmt.Println(sum == 99999*100000/2)
}
