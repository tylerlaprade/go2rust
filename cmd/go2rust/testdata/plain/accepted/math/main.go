package main

import (
	"fmt"
	"math"
)

func main() {
	z := 0.0
	for _, x := range [10]float64{0, -z, 1 / z, -1 / z, z / z, -0.1, 0.5, -7, math.Pi, math.E} {
		for _, y := range [5]float64{math.Sqrt(x), math.Abs(x), math.Trunc(x), math.Floor(x), math.Ceil(x)} {
			fmt.Println(y != y, 1/y < 0, y == 0, y == 1, y == 1/z, y == -1/z)
		}
	}
}
