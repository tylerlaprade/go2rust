package main

import (
	"fmt"
	"math"
)

func main() {
	x := 2.0
	y := math.Sqrt(x) * math.Pi
	var z float32 = 0.1
	fmt.Println(y > 4.4, y < 4.5, z == 0.1, float64(z) == 0.1, math.Floor(-1.5) == -2, math.Ceil(1.2) == 2, math.Trunc(-1.7) == -1, math.Abs(-x) == x, x/0 > 1e300, -x == -2)
}
