package main

import (
	"errors"
	"fmt"
	"math"
	"os"
)

type Reading struct {
	Sensor string
	Value  float64
	Scale  float32
}

func total(xs []float64) float64 {
	t := 0.0
	for _, x := range xs {
		t += x
	}
	return t
}

func Pair[K comparable, V any](k K, v V) string { return fmt.Sprintf("%v=%v", k, v) }

func main() {
	fmt.Printf("%v %v %v %v\n", 1e6, 123456.0, 1234567.0, 0.0001)
	fmt.Printf("%v %v %v\n", 0.00001234, 1e21, -2.5e-7)
	r := Reading{"temp", 1500000, 0.125}
	fmt.Printf("%v reads %v at scale %v\n", r.Sensor, r.Value, r.Scale)
	s := fmt.Sprintf("total=%v avg=%v", total([]float64{1e6, 2e6}), total([]float64{3})/7)
	fmt.Println(s)
	err := fmt.Errorf("value %v out of range", 2.5e10)
	fmt.Println(err, errors.Unwrap(err) == nil)
	fmt.Fprintf(os.Stdout, "%v %v %v\n", math.Inf(1), math.Inf(-1), math.NaN())
	vals := []float64{1e-5, 99999, 100000, 1000000}
	for i, v := range vals {
		fmt.Printf("%d:%v ", i, v)
	}
	fmt.Println()
	var f32 float32 = 16777216
	fmt.Printf("%v %v %.2f %8.3f|\n", f32, float32(1e-6), 1e6, 3.14159)
	fmt.Println(Pair("x", 1e6), Pair(1.5, 1e-9), Pair("n", 42))
}
