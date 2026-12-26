package main

import (
	"fmt"
	"math"
	"math/bits"
	"os"
	"strings"
	"time"
)

const count = 1024

var (
	floats [count]float64
	words  [count]uint64
	sum    float64
	total  uint64
)

func measure(name string, f func()) {
	if len(os.Args) > 1 && !strings.Contains(name, os.Args[1]) {
		return
	}
	best := time.Hour
	for range 40 {
		s := time.Now()
		for range 20 {
			f()
		}
		best = min(best, time.Since(s))
	}
	fmt.Printf("%-16s %6.2f\n", name, float64(best.Nanoseconds())/(20*count))
}

func main() {
	x := uint64(88172645463325252)
	for i := range count {
		x ^= x << 13
		x ^= x >> 7
		x ^= x << 17
		words[i] = x >> (x & 31)
		floats[i] = float64(x>>40) / 1000
	}
	measure("Sqrt", func() {
		s := 0.0
		for i := range floats {
			s += math.Sqrt(floats[i])
		}
		sum += s
	})
	measure("Floor", func() {
		s := 0.0
		for i := range floats {
			s += math.Floor(floats[i])
		}
		sum += s
	})
	measure("Ceil", func() {
		s := 0.0
		for i := range floats {
			s += math.Ceil(floats[i])
		}
		sum += s
	})
	measure("Trunc", func() {
		s := 0.0
		for i := range floats {
			s += math.Trunc(floats[i])
		}
		sum += s
	})
	measure("Round", func() {
		s := 0.0
		for i := range floats {
			s += math.Round(floats[i])
		}
		sum += s
	})
	measure("RoundToEven", func() {
		s := 0.0
		for i := range floats {
			s += math.RoundToEven(floats[i])
		}
		sum += s
	})
	measure("Abs", func() {
		s := 0.0
		for i := range floats {
			s += math.Abs(floats[i])
		}
		sum += s
	})
	measure("Copysign", func() {
		s := 0.0
		for i := range floats {
			s += math.Copysign(floats[i], s-1e6)
		}
		sum += s
	})
	measure("FMA", func() {
		s := 0.0
		for i := range floats {
			s = math.FMA(floats[i], 0.5, s)
		}
		sum += s
	})
	measure("TrailingZeros64", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.TrailingZeros64(words[i]))
		}
		total += s
	})
	measure("TrailingZeros32", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.TrailingZeros32(uint32(words[i])))
		}
		total += s
	})
	measure("TrailingZeros16", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.TrailingZeros16(uint16(words[i])))
		}
		total += s
	})
	measure("TrailingZeros8", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.TrailingZeros8(uint8(words[i])))
		}
		total += s
	})
	measure("TrailingZeros", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.TrailingZeros(uint(words[i])))
		}
		total += s
	})
	measure("Len64", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.Len64(words[i]))
		}
		total += s
	})
	measure("Len32", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.Len32(uint32(words[i])))
		}
		total += s
	})
	measure("Len16", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.Len16(uint16(words[i])))
		}
		total += s
	})
	measure("Len8", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.Len8(uint8(words[i])))
		}
		total += s
	})
	measure("Len", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.Len(uint(words[i])))
		}
		total += s
	})
	measure("OnesCount64", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.OnesCount64(words[i]))
		}
		total += s
	})
	measure("OnesCount32", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.OnesCount32(uint32(words[i])))
		}
		total += s
	})
	measure("OnesCount16", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.OnesCount16(uint16(words[i])))
		}
		total += s
	})
	measure("OnesCount8", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.OnesCount8(uint8(words[i])))
		}
		total += s
	})
	measure("OnesCount", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.OnesCount(uint(words[i])))
		}
		total += s
	})
	measure("Reverse64", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.Reverse64(words[i]))
		}
		total += s
	})
	measure("Reverse32", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.Reverse32(uint32(words[i])))
		}
		total += s
	})
	measure("Reverse16", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.Reverse16(uint16(words[i])))
		}
		total += s
	})
	measure("Reverse8", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.Reverse8(uint8(words[i])))
		}
		total += s
	})
	measure("Reverse", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.Reverse(uint(words[i])))
		}
		total += s
	})
	measure("LeadingZeros64", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.LeadingZeros64(words[i]))
		}
		total += s
	})
	measure("LeadingZeros32", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.LeadingZeros32(uint32(words[i])))
		}
		total += s
	})
	measure("LeadingZeros16", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.LeadingZeros16(uint16(words[i])))
		}
		total += s
	})
	measure("LeadingZeros8", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.LeadingZeros8(uint8(words[i])))
		}
		total += s
	})
	measure("LeadingZeros", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.LeadingZeros(uint(words[i])))
		}
		total += s
	})
	measure("ReverseBytes64", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.ReverseBytes64(words[i]))
		}
		total += s
	})
	measure("ReverseBytes32", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.ReverseBytes32(uint32(words[i])))
		}
		total += s
	})
	measure("ReverseBytes16", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.ReverseBytes16(uint16(words[i])))
		}
		total += s
	})
	measure("RotateLeft64", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.RotateLeft64(words[i], i))
		}
		total += s
	})
	measure("RotateLeft32", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.RotateLeft32(uint32(words[i]), i))
		}
		total += s
	})
	measure("RotateLeft16", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.RotateLeft16(uint16(words[i]), i))
		}
		total += s
	})
	measure("RotateLeft8", func() {
		s := uint64(0)
		for i := range words {
			s += uint64(bits.RotateLeft8(uint8(words[i]), i))
		}
		total += s
	})
	measure("Mul64", func() {
		s := uint64(0)
		for i := range words {
			a, b := bits.Mul64(words[i], s|1)
			s += a ^ b
		}
		total += s
	})
	measure("Div64", func() {
		s := uint64(0)
		for i := range words {
			a, b := bits.Div64(s>>40, words[i], words[i]|1<<62)
			s += a ^ b
		}
		total += s
	})
	measure("Add64", func() {
		s := uint64(0)
		for i := range words {
			a, b := bits.Add64(words[i], s, s>>63)
			s += a ^ b
		}
		total += s
	})
	measure("Sub64", func() {
		s := uint64(0)
		for i := range words {
			a, b := bits.Sub64(words[i], s, s>>63)
			s += a ^ b
		}
		total += s
	})
	measure("Add64 chain", func() {
		var c, s uint64
		for i := 0; i+4 <= len(words); i += 4 {
			var a, b, d, e uint64
			a, c = bits.Add64(words[i], s, c)
			b, c = bits.Add64(words[i+1], s, c)
			d, c = bits.Add64(words[i+2], s, c)
			e, c = bits.Add64(words[i+3], s, c)
			s += a ^ b ^ d ^ e
		}
		total += s
	})
	if sum == 0 && total == 0 {
		fmt.Println()
	}
}
