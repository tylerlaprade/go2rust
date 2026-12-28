package main

import (
	"fmt"
	"math"
	"sync"
)

func main() {
	for _, text := range []string{"0", "-2.5 rest", "6.02214076e23mol", "5e-324", "1.7976931348623157e308", "0.1,0.2", "none"} {
		n, rest := parse(text)
		fmt.Printf("%q %v %#x %q\n", text, n, math.Float64bits(n), rest)
	}
	sums := make([]float64, 8)
	var done sync.WaitGroup
	for i := range sums {
		done.Go(func() {
			for j := range 1000 {
				n, _ := parse(fmt.Sprintf("%d.%03d", i, j))
				sums[i] += n
			}
		})
	}
	done.Wait()
	for _, sum := range sums {
		fmt.Printf("%.3f\n", sum)
	}
}
