package main

import (
	"fmt"
	"math"
	"math/bits"
	"runtime"
)

const nansAreAllOne = true

var edges = []uint64{
	0, 1, 0x000FFFFFFFFFFFFF, 0x0010000000000000, 0x3CA0000000000000,
	0x3FDFFFFFFFFFFFFF, 0x3FE0000000000000, 0x3FE0000000000001, 0x3FEFFFFFFFFFFFFF,
	0x3FF0000000000000, 0x3FF0000000000001, 0x3FF8000000000000, 0x4004000000000000,
	0x400C000000000000, 0x431FFFFFFFFFFFFF, 0x432FFFFFFFFFFFFF, 0x4330000000000000,
	0x4330000000000001, 0x7FE0000000000000, 0x7FEFFFFFFFFFFFFF, 0x7FF0000000000000,
	0x7FF0000000000001, 0x7FF8000000000000, 0x7FF8000000000123, 0x7FF8000000000001,
}

func bitsOf(x float64) uint64 {
	if nansAreAllOne && x != x {
		return 0x7FF8000000000001
	}
	return math.Float64bits(x)
}

type sum uint64

func (s *sum) add(words ...uint64) {
	for _, w := range words {
		*s = (*s ^ sum(w)) * 1099511628211
		*s ^= *s >> 29
	}
}

type random uint64

func (r *random) next() uint64 {
	*r ^= *r << 13
	*r ^= *r >> 7
	*r ^= *r << 17
	return uint64(*r)
}

func (r *random) near(exponent, spread uint64) float64 {
	b := r.next()
	e := exponent - spread + r.next()%(2*spread)
	return math.Float64frombits(b&(1<<63) | e<<52 | b>>12)
}

var ofOne = []struct {
	name   string
	direct func(x float64) float64
	value  func(x float64) float64
}{
	{"Sqrt", func(x float64) float64 { return math.Sqrt(x) }, math.Sqrt},
	{"Floor", func(x float64) float64 { return math.Floor(x) }, math.Floor},
	{"Ceil", func(x float64) float64 { return math.Ceil(x) }, math.Ceil},
	{"Trunc", func(x float64) float64 { return math.Trunc(x) }, math.Trunc},
	{"Round", func(x float64) float64 { return math.Round(x) }, math.Round},
	{"RoundToEven", func(x float64) float64 { return math.RoundToEven(x) }, math.RoundToEven},
	{"Abs", func(x float64) float64 { return math.Abs(x) }, math.Abs},
	{"Sqrt of a float32", func(x float64) float64 { return float64(float32(math.Sqrt(float64(float32(x))))) }, math.Sqrt},
	{"Floor of a float32", func(x float64) float64 { return float64(float32(math.Floor(float64(float32(x))))) }, math.Floor},
}

func float64s() {
	var values []float64
	for _, e := range edges {
		values = append(values, math.Float64frombits(e), math.Float64frombits(e|1<<63))
	}
	for _, f := range ofOne {
		fmt.Print(f.name, ":")
		for _, x := range values {
			fmt.Printf(" %x", bitsOf(f.direct(x)))
			if !nansAreAllOne && x != x {
				continue
			}
			if v := bitsOf(f.value(x)); v != bitsOf(f.direct(x)) && f.name[len(f.name)-2:] != "32" {
				fmt.Printf(" (%x through a value)", v)
			}
		}
		r, s := random(88172645463325252), sum(0)
		for range 200000 {
			s.add(bitsOf(f.direct(r.near(1040, 24))))
			s.add(bitsOf(f.direct(math.Float64frombits(r.next()))))
		}
		fmt.Printf("\n  %x\n", uint64(s))
	}
	var copied, fused sum
	for _, x := range values {
		for _, y := range values {
			copied.add(bitsOf(math.Copysign(x, y)))
			for _, z := range values {
				fused.add(bitsOf(math.FMA(x, y, z)))
			}
		}
	}
	fmt.Printf("Copysign %x FMA %x\n", uint64(copied), uint64(fused))
	for _, e := range [][2]uint64{{1023, 1023}, {512, 24}, {520, 60}, {1500, 1980}, {30, 40}} {
		r, s := random(88172645463325252), sum(0)
		for range 200000 {
			x, y, z := r.near(e[0], 24), r.near(e[0], 24), r.near(e[1], 20)
			s.add(bitsOf(math.FMA(x, y, z)), bitsOf(math.FMA(x, y, -float64(x*y))))
		}
		fmt.Printf("FMA near %d: %x\n", e, uint64(s))
	}
	fmt.Println(math.Sqrt(2), math.Sqrt(-1), math.Floor(-0.5), math.Round(-0.4), math.RoundToEven(2.5), math.Abs(-3), math.FMA(0.1, 10, -1))
}

func theProcessorsOwn(x float64) string {
	own := uint64(0x7FF8000000000000)
	if runtime.GOARCH == "amd64" {
		own |= 1 << 63
	}
	if math.Float64bits(x) == own {
		return "the processor's own NaN"
	}
	return fmt.Sprintf("%x", math.Float64bits(x))
}

func constants() {
	exact := func(name string, x float64) {
		fmt.Printf("%s: %x %v\n", name, math.Float64bits(x), math.Signbit(x))
	}
	exact("half of a NaN", math.NaN()/2)
	exact("a NaN and 1", math.Float64frombits(0x7FF8000000000123)+1)
	exact("a signaling NaN and 1", math.Float64frombits(0x7FF0000000000123)+1)
	exact("a negative NaN twice", math.Float64frombits(0xFFF8000000000123)*2)
	exact("a wider NaN", float64(math.Float32frombits(0x7FC00123)))
	exact("a wider signaling NaN", float64(math.Float32frombits(0xFF800123)))
	exact("no NaN", math.Float64frombits(0x3FF8000000000000)*2)
	fmt.Printf("a narrower NaN: %x\n", math.Float32bits(float32(math.Float64frombits(0x7FF8012300000000))))
	fmt.Printf("a float32 NaN and 1: %x\n", math.Float32bits(math.Float32frombits(0xFFC00123)+1))
	endless, none := math.Inf(1), math.Float64frombits(0)
	fmt.Println("Inf - Inf:", theProcessorsOwn(endless-endless))
	fmt.Println("Inf + -Inf:", theProcessorsOwn(endless+math.Inf(-1)))
	fmt.Println("0 * Inf:", theProcessorsOwn(none*endless))
	fmt.Println("0 / 0:", theProcessorsOwn(none/none))
	fmt.Println("Inf / Inf:", theProcessorsOwn(endless/endless))
	fmt.Println("Sqrt(-1):", theProcessorsOwn(math.Sqrt(-1)))
	fmt.Println("Sqrt(-Inf):", theProcessorsOwn(math.Sqrt(math.Inf(-1))))
	for _, x := range []float64{math.NaN(), math.Float64frombits(0xFFF0000000000123)} {
		for _, f := range ofOne[:len(ofOne)-2] {
			y := f.direct(x)
			if f.name == "Round" && math.Float64bits(x) == 0xFFF0000000000123 {
				want := map[string]uint64{"amd64": 0xFFF0000000000123, "arm64": 0xFFF8000000000123}[runtime.GOARCH]
				fmt.Println("Round leaves a signaling NaN as it is on Intel only:", math.Float64bits(y) == want)
				continue
			}
			exact(f.name, y)
		}
	}
	exact("Sqrt of a constant NaN", math.Sqrt(math.Float64frombits(0xFFF8000000000123)))
	exact("Floor of a constant NaN", math.Floor(math.Float64frombits(0xFFF0000000000123)))
	exact("Copysign of a constant NaN", math.Copysign(math.NaN(), -1))
}

func integers() {
	var words []uint64
	for i := range 65 {
		words = append(words, 1<<i, 1<<i-1, ^uint64(0)<<i)
	}
	r := random(88172645463325252)
	for range 20000 {
		words = append(words, r.next(), r.next()>>(r.next()&63))
	}
	var zeros, length, ones, turned, wide sum
	for i, w := range words {
		zeros.add(uint64(bits.TrailingZeros(uint(w))), uint64(bits.TrailingZeros64(w)), uint64(bits.TrailingZeros32(uint32(w))), uint64(bits.TrailingZeros16(uint16(w))), uint64(bits.TrailingZeros8(uint8(w))))
		length.add(uint64(bits.Len(uint(w))), uint64(bits.Len64(w)), uint64(bits.Len32(uint32(w))), uint64(bits.Len16(uint16(w))), uint64(bits.Len8(uint8(w))), uint64(bits.LeadingZeros64(w)), uint64(bits.LeadingZeros8(uint8(w))))
		ones.add(uint64(bits.OnesCount(uint(w))), uint64(bits.OnesCount64(w)), uint64(bits.OnesCount32(uint32(w))), uint64(bits.OnesCount16(uint16(w))), uint64(bits.OnesCount8(uint8(w))))
		turned.add(bits.Reverse64(w), uint64(bits.Reverse32(uint32(w))), uint64(bits.Reverse16(uint16(w))), uint64(bits.Reverse8(uint8(w))), bits.ReverseBytes64(w), uint64(bits.ReverseBytes32(uint32(w))), uint64(bits.ReverseBytes16(uint16(w))))
		for _, by := range []int{i % 131, -i % 131} {
			turned.add(bits.RotateLeft64(w, by), uint64(bits.RotateLeft32(uint32(w), by)), uint64(bits.RotateLeft16(uint16(w), by)), uint64(bits.RotateLeft8(uint8(w), by)))
		}
		v := words[(i*7+3)%len(words)]
		high, low := bits.Mul64(w, v)
		plus, carried := bits.Add64(w, v, w&1)
		minus, borrowed := bits.Sub64(w, v, v&1)
		wide.add(high, low, plus, carried, minus, borrowed)
		if v != 0 {
			wide.add(bits.Div64(w%v, high, v))
		}
	}
	fmt.Printf("TrailingZeros %x Len %x OnesCount %x\n", uint64(zeros), uint64(length), uint64(ones))
	fmt.Printf("Reverse and RotateLeft %x Mul64, Add64, Sub64 and Div64 %x\n", uint64(turned), uint64(wide))
	for _, c := range [][3]uint64{{1, 2, 0}, {5, 0, 5}} {
		func() {
			defer func() { fmt.Println("Div64", c, recover()) }()
			fmt.Println(bits.Div64(c[0], c[1], c[2]))
		}()
	}
}

func main() {
	float64s()
	constants()
	integers()
}
