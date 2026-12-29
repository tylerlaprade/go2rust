package main

import (
	"fmt"
	"math"
	"runtime"
)

type celsius float64

type reading float32

var values = map[string]uint64{
	"zero":            0,
	"minus zero":      1 << 63,
	"five":            0x4014000000000000,
	"infinity":        0x7ff0000000000000,
	"minus infinity":  0xfff0000000000000,
	"quiet":           0x7ff8000000000004,
	"minus quiet":     0xfff8000000000008,
	"signaling":       0x7ff0000000000003,
	"minus signaling": 0xfff0000000000010,
}

var names = []string{"zero", "minus zero", "five", "infinity", "minus infinity", "quiet", "minus quiet", "signaling", "minus signaling"}

func hash(sum, bits uint64) uint64 {
	return (sum ^ bits) * 1099511628211
}

func main() {
	var builtin, library, single, named uint64
	for _, i := range names {
		for _, j := range names {
			x, y := math.Float64frombits(values[i]), math.Float64frombits(values[j])
			if x == x && y == y {
				fmt.Printf("%v, %v: %x %x %x %x\n", i, j, math.Float64bits(min(x, y)), math.Float64bits(max(x, y)), math.Float64bits(math.Min(x, y)), math.Float64bits(math.Max(x, y)))
			}
			for _, v := range []float64{min(x, y), max(x, y), min(x, y, 1)} {
				builtin = hash(builtin, math.Float64bits(v))
			}
			library = hash(hash(library, math.Float64bits(math.Min(x, y))), math.Float64bits(math.Max(x, y)))
			named = hash(hash(named, math.Float64bits(float64(min(celsius(x), celsius(y))))), math.Float64bits(float64(max(celsius(x), celsius(y)))))
			a, b := math.Float32frombits(uint32(values[i]>>32|values[i]&0xff)), math.Float32frombits(uint32(values[j]>>32|values[j]&0xff))
			single = hash(hash(single, uint64(math.Float32bits(min(a, b)))), uint64(math.Float32bits(max(a, b))))
			single = hash(single, uint64(math.Float32bits(float32(min(reading(a), reading(b))))))
		}
	}
	n := math.Float64frombits(0x7ff0000000000003)
	got := fmt.Sprintf("%x %x %x %x %x %x", builtin, library, single, named, math.Float64bits(min(0, n)), math.Float64bits(math.Min(0, n)))
	want := map[string]string{
		"arm64": "3e68bddf612ebd1e 1f684dbfe7a24164 a5323878a5752c62 f52170b003ef0118 7ff8000000000003 7ff8000000000003",
		"amd64": "16a8b588ad1b9d8b 8c189bd7ef53e88 e7dd51c6c7379d8b 62d1331d604a936e 7ff0000000000003 7ff8000000000001",
	}
	if got != want[runtime.GOARCH] {
		fmt.Println(runtime.GOARCH, got)
	}
}
