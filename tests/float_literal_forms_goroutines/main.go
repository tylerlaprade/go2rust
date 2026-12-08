package main

import (
	"fmt"
	"sync"
)

// Float literals Go writes with a bare dot before an exponent, a leading
// dot, a hex mantissa or underscores, computed on goroutines.
func main() {
	scales := []float64{1.e3, 2.E-2, .5, 0x1p-2, 1_000.25, 6.e0}
	out := make([]float64, len(scales))
	var wg sync.WaitGroup
	for i, s := range scales {
		wg.Add(1)
		go func(i int, s float64) {
			defer wg.Done()
			out[i] = s*1.e1 + .5
		}(i, s)
	}
	wg.Wait()
	fmt.Println(out)
	var f32 float32 = 1.e-1
	fmt.Println(f32*10., 3.E2/1.e2)
}
