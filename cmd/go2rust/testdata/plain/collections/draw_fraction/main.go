package main

import (
	"fmt"
	"math"
	"math/rand"
)

func rains(chance float32) bool { return rand.Float32() < chance }

func main() {
	inside, fine, low, wet := true, false, 0, 0
	for i := 0; i < 4096; i++ {
		f := rand.Float32()
		if f < 0 || f >= 1 {
			inside = false
		}
		steps := float64(f) * 16777216
		if math.Trunc(steps) != steps {
			fine = true
		}
		if f < 0.5 {
			low++
		}
		if rains(0.25) {
			wet++
		}
	}
	fmt.Println(inside, fine, low > 1700 && low < 2400, wet > 750 && wet < 1300)
	fmt.Println(rains(0), rains(1))
}
