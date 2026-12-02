package main

import "math"

// The builtin print and println write a float as the runtime does, with
// seven significant digits and a three-digit exponent, and a complex number
// as its two parts in parentheses.

func main() {
	vals := []float64{0, 1, -1, 0.1, 1.0 / 3, 2.0 / 3, 123456789, 9.9999999, 99999995, 1e-300, 5e-324, 1.7976931348623157e308, 0.5, 1234.5678}
	for _, v := range vals {
		println(v)
	}
	negZero := math.Copysign(0, -1)
	println(negZero, math.NaN(), math.Inf(1), math.Inf(-1))
	var f float32 = 1.1
	var c64 complex64 = complex(1.5, -2)
	println(f, c64, 3.25)
}
