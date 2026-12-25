package main

import (
	"fmt"
	"math"
	"slices"
)

func main() {
	a, b := complex64(complex(9.5832759, 5.236225)), complex64(complex(-4.036372, 9.5832759))
	fmt.Println(a*b, a/b)
	a *= b
	b /= a
	fmt.Println(a, b)

	seed := uint32(1)
	part := func() float32 {
		seed ^= seed << 13
		seed ^= seed >> 17
		seed ^= seed << 5
		return float32(seed)/(1<<29) - 4
	}
	for range 200 {
		x, y := complex(part(), part()), complex(part(), part())
		fmt.Println(x*y, x/y, "of", x, y)
	}

	infinity := float32(math.Inf(1))
	edges := []float32{0, float32(math.Copysign(0, -1)), 1, -1, infinity, -infinity, float32(math.NaN()), math.MaxFloat32, math.SmallestNonzeroFloat32}
	var values []complex64
	for _, re := range edges {
		for _, im := range edges {
			values = append(values, complex(re, im))
		}
	}
	for _, x := range values {
		for _, y := range slices.Clone(values) {
			fmt.Println(x*y, x/y, "of", x, y)
		}
	}
}
