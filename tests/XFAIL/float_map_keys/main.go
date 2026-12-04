package main

import (
	"fmt"
	"sort"
)

func main() {
	prices := []float64{9.99, 4.5, 9.99, 12, 4.5, 9.99}
	counts := map[float64]int{}
	for _, p := range prices {
		counts[p]++
	}
	keys := make([]float64, 0, len(counts))
	for k := range counts {
		keys = append(keys, k)
	}
	sort.Float64s(keys)
	for _, k := range keys {
		fmt.Printf("%.2f x%d\n", k, counts[k])
	}
	weights := map[float32]string{0.5: "half", 0.25: "quarter"}
	weights[-0.0] = "zero"
	delete(weights, 0.25)
	fmt.Println(weights, counts[100], len(counts))
}
