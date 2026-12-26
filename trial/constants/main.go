package main

import (
	"fmt"
	"math"
)

func show(name string, xs ...float64) {
	fmt.Print(name)
	for _, x := range xs {
		fmt.Printf(" %x", math.Float64bits(x))
	}
	fmt.Println()
}

func main() {
	nan := math.NaN()
	quiet, negative := math.Float64frombits(0x7FF8000000000123), math.Float64frombits(0xFFF8000000000456)
	signaling := math.Float64frombits(0x7FF0000000000001)
	inf, zero := math.Inf(1), 0.0
	show("Sqrt", math.Sqrt(-1), math.Sqrt(-inf), math.Sqrt(nan), math.Sqrt(quiet), math.Sqrt(negative), math.Sqrt(signaling), math.Sqrt(math.Copysign(0, -1)))
	show("Floor", math.Floor(nan), math.Floor(quiet), math.Floor(negative), math.Floor(signaling))
	show("Ceil", math.Ceil(nan), math.Ceil(quiet), math.Ceil(negative), math.Ceil(signaling))
	show("Trunc", math.Trunc(nan), math.Trunc(quiet), math.Trunc(negative), math.Trunc(signaling))
	show("Round", math.Round(nan), math.Round(quiet), math.Round(negative), math.Round(signaling))
	show("RoundToEven", math.RoundToEven(nan), math.RoundToEven(quiet), math.RoundToEven(negative), math.RoundToEven(signaling))
	show("Abs", math.Abs(nan), math.Abs(quiet), math.Abs(negative), math.Abs(signaling))
	show("FMA", math.FMA(inf, zero, 1), math.FMA(inf, zero, quiet), math.FMA(quiet, negative, 1), math.FMA(negative, quiet, signaling), math.FMA(1, quiet, negative), math.FMA(1, 2, negative), math.FMA(inf, 1, -inf), math.FMA(signaling, quiet, 1), math.FMA(zero, inf, negative))
}
