package main

import (
	"fmt"
	"maps"
	"math"
	"slices"
	"sort"
)

type Histogram struct {
	buckets map[float64]int
	width   float64
}

func (h *Histogram) Add(v float64) {
	b := math.Floor(v/h.width) * h.width
	h.buckets[b]++
}

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	h := &Histogram{buckets: map[float64]int{}, width: 0.5}
	for _, v := range []float64{0.1, 0.4, 0.7, 1.2, 1.4, -0.3} {
		h.Add(v)
	}
	fmt.Println(h.buckets, len(h.buckets))
	keys := slices.Sorted(maps.Keys(h.buckets))
	fmt.Println(keys)
	m := map[float64]string{math.NaN(): "a", math.Inf(1): "inf", math.Inf(-1): "-inf", 2: "two"}
	m[math.NaN()] = "b"
	fmt.Println(len(m), m[2], m[math.Inf(1)])
	_, ok := m[math.NaN()]
	fmt.Println(ok)
	var fks []float64
	for k := range m {
		if !math.IsNaN(k) {
			fks = append(fks, k)
		}
	}
	sort.Float64s(fks)
	fmt.Println(fks)
	fmt.Println(map[float64]bool{-0.0: true, 0.25: false})
	small := map[float32]int{1.5: 1}
	small[1.5] += 2
	fmt.Println(small)
	clear(m)
	fmt.Println(len(m))
}
