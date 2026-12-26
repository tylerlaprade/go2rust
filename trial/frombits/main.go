package main

import (
	"encoding/binary"
	"fmt"
	"math"
	"time"
)

func sum(words []uint64) float64 {
	total := 0.0
	for _, w := range words {
		total += math.Float64frombits(w)
	}
	return total
}

func decode(into []float64, from []byte) {
	for i := range into {
		into[i] = math.Float64frombits(binary.LittleEndian.Uint64(from[i*8:]))
	}
}

func decode32(into []float32, from []byte) {
	for i := range into {
		into[i] = math.Float32frombits(binary.LittleEndian.Uint32(from[i*4:]))
	}
}

func scale(into []float64, words []uint64) {
	for i, w := range words {
		into[i] = math.Float64frombits(w) * 1.5
	}
}

func main() {
	const n = 4096
	words, raw := make([]uint64, n), make([]byte, n*8)
	for i := range words {
		words[i] = math.Float64bits(float64(i) / 7)
		binary.LittleEndian.PutUint64(raw[i*8:], words[i])
	}
	into, into32 := make([]float64, n), make([]float32, n)
	kept := 0.0
	for _, b := range []struct {
		name string
		run  func()
	}{
		{"sum", func() { kept += sum(words) }},
		{"decode", func() { decode(into, raw); kept += into[9] }},
		{"decode32", func() { decode32(into32, raw); kept += float64(into32[9]) }},
		{"scale", func() { scale(into, words); kept += into[9] }},
		{"exp", func() { for _, x := range into { kept += math.Exp(-x / 100) } }},
		{"log", func() { for _, x := range into { kept += math.Log(x + 1) } }},
	} {
		best := time.Hour
		for range 40 {
			start := time.Now()
			for range 50 {
				b.run()
			}
			best = min(best, time.Since(start))
		}
		fmt.Printf("%-10s %6.3f\n", b.name, float64(best.Nanoseconds())/50/n)
	}
	if kept == 1 {
		fmt.Println(kept)
	}
}
