package main

import (
	"fmt"
	"math"
	"math/cmplx"
	"slices"
)

var seed uint64 = 1

func bits() uint64 {
	seed ^= seed << 13
	seed ^= seed >> 7
	seed ^= seed << 17
	return seed
}

func fraction() float64 { return float64(bits()>>11) / (1 << 53) }

var edges = []float64{
	0, math.Copysign(0, -1), math.Inf(1), math.Inf(-1), math.NaN(),
	math.SmallestNonzeroFloat64, -math.SmallestNonzeroFloat64, 0x1p-1022, 0x1p-1023, 0x1p-54, 0x1p-28, -0x1p-28, 0x1p-29,
	0.5, -0.5, 1, -1, 2, -2, 3, 10, 100, 1e10, -1e10, 0x1p53, 0x1p1023, math.MaxFloat64, -math.MaxFloat64,
	math.Pi, math.E, math.Ln2, math.Sqrt2, math.Sqrt2 / 2, math.Nextafter(math.Sqrt2/2, 0), math.Nextafter(1, 0), math.Nextafter(1, 2),
	709.78, 7.09782712893383973096e+02, 709.79, -708.4, -744.4, -7.45133219101941108420e+02, -745.2, 1023.9, 1024, -1022.5, -1074, -1075,
}

var one = []struct {
	name string
	f    func(float64) float64
}{
	{"Acos", math.Acos}, {"Acosh", math.Acosh}, {"Asin", math.Asin}, {"Asinh", math.Asinh}, {"Atan", math.Atan}, {"Atanh", math.Atanh},
	{"Cbrt", math.Cbrt}, {"Ceil", math.Ceil}, {"Cos", math.Cos}, {"Cosh", math.Cosh}, {"Erf", math.Erf}, {"Erfc", math.Erfc},
	{"Erfcinv", math.Erfcinv}, {"Erfinv", math.Erfinv}, {"Exp", math.Exp}, {"Exp2", math.Exp2}, {"Expm1", math.Expm1}, {"Floor", math.Floor},
	{"Gamma", math.Gamma}, {"J0", math.J0}, {"J1", math.J1}, {"Log", math.Log}, {"Log10", math.Log10}, {"Log1p", math.Log1p}, {"Log2", math.Log2},
	{"Logb", math.Logb}, {"Round", math.Round}, {"RoundToEven", math.RoundToEven}, {"Sin", math.Sin}, {"Sinh", math.Sinh}, {"Sqrt", math.Sqrt},
	{"Tan", math.Tan}, {"Tanh", math.Tanh}, {"Trunc", math.Trunc}, {"Y0", math.Y0}, {"Y1", math.Y1},
	{"Lgamma", func(x float64) float64 { v, sign := math.Lgamma(x); return v * float64(sign) }},
}

var two = []struct {
	name string
	f    func(float64, float64) float64
}{
	{"Atan2", math.Atan2}, {"Dim", math.Dim}, {"Hypot", math.Hypot}, {"Max", math.Max}, {"Min", math.Min}, {"Mod", math.Mod},
	{"Nextafter", math.Nextafter}, {"Pow", math.Pow}, {"Remainder", math.Remainder},
}

var complexes = []struct {
	name string
	f    func(complex128) complex128
}{
	{"cmplx.Acos", cmplx.Acos}, {"cmplx.Asin", cmplx.Asin}, {"cmplx.Atan", cmplx.Atan}, {"cmplx.Cos", cmplx.Cos}, {"cmplx.Exp", cmplx.Exp},
	{"cmplx.Log", cmplx.Log}, {"cmplx.Sin", cmplx.Sin}, {"cmplx.Sqrt", cmplx.Sqrt}, {"cmplx.Tan", cmplx.Tan}, {"cmplx.Tanh", cmplx.Tanh},
}

func functions() {
	inputs := slices.Clone(edges)
	for range 400 {
		x := fraction()
		inputs = append(inputs, x, x*32, x*-32, x*1024, x*-1024, math.Float64frombits(bits()))
	}
	for _, x := range inputs {
		for _, o := range one {
			fmt.Println(o.name, o.f(x), "of", x)
		}
		whole, part := math.Modf(x)
		frac, exp := math.Frexp(x)
		sin, cos := math.Sincos(x)
		fmt.Println("Modf", whole, part, "of", x)
		fmt.Println("Frexp", frac, exp, "of", x)
		fmt.Println("Sincos", sin, cos, "of", x)
	}
	pairs := [][2]float64{}
	for _, x := range edges {
		for _, y := range edges {
			pairs = append(pairs, [2]float64{x, y})
		}
	}
	for range 1000 {
		x, y := fraction(), fraction()
		pairs = append(pairs, [2]float64{x * 16, y * 4}, [2]float64{x * 16, y * -4}, [2]float64{math.Float64frombits(bits()), y * 2})
	}
	for _, p := range pairs {
		for _, t := range two {
			fmt.Println(t.name, t.f(p[0], p[1]), "of", p[0], p[1])
		}
		fmt.Println("Ldexp", math.Ldexp(p[0], int(int8(math.Float64bits(p[1])>>40))), "of", p[0], p[1])
	}
	for _, p := range pairs[len(edges)*len(edges):] {
		z := complex(p[0], p[1])
		for _, c := range complexes {
			fmt.Println(c.name, c.f(z), "of", z)
		}
		fmt.Println("cmplx.Abs", cmplx.Abs(z), cmplx.Phase(z), "of", z)
		fmt.Println("cmplx.Pow", cmplx.Pow(z, complex(0.5, 0.25)), "of", z)
	}
}

func complex64Edges() {
	infinity := float32(math.Inf(1))
	parts := []float32{0, float32(math.Copysign(0, -1)), 1, -1, infinity, -infinity, float32(math.NaN()), math.MaxFloat32, math.SmallestNonzeroFloat32}
	var values []complex64
	for _, re := range parts {
		for _, im := range parts {
			values = append(values, complex(re, im))
		}
	}
	for _, x := range values {
		for _, y := range values {
			fmt.Println("complex64", x*y, x/y, "of", x, y)
		}
	}
}

func arithmetic() {
	for range 1000 {
		a, b, c := fraction()*10, fraction()*10, fraction()-5
		fmt.Println("sums", a*b+c, a*b-c, c-a*b, a/b*c, a*b+b*c, -(a*b)+c, a*b+c*c-b/a, "of", a, b, c)
		d, e, f := float32(a), float32(b), float32(c)
		fmt.Println("float32", d*e+f, d*e-f, f-d*e, d/e*f, float64(d)*float64(e)+float64(f), "of", d, e, f)
		y, z := complex(a, b), complex(c, a)
		fmt.Println("complex", y*z, y/z, y*z+y, z-y*y, complex64(y)*complex64(z), complex64(y)/complex64(z), "of", y, z)
		fmt.Println("FMA", math.FMA(a, b, c), "of", a, b, c)
		fmt.Println("conversions", int64(a*1e15), uint32(b*1e8), int8(c*10), float32(a*b), "of", a, b, c)
	}
	for range 200 {
		var xs [20]float64
		sum := 0.0
		for i := range xs {
			xs[i] = fraction() * 100
			sum += xs[i]
		}
		mean, squares, weighted := sum/20, 0.0, 0.0
		for i, x := range xs {
			squares += (x - mean) * (x - mean)
			weighted += x * float64(i)
		}
		fmt.Println("averages", mean, math.Sqrt(squares/20), weighted)
	}
	x, y, z := 1.0, 1.0, 1.0
	for i := range 5000 {
		x, y, z = x+0.01*(10*(y-x)), y+0.01*(x*(28-z)-y), z+0.01*(x*y-8.0/3*z)
		if i%50 == 0 {
			fmt.Println("orbit", x, y, z)
		}
	}
}

type celsius float64

type degrees int16

//go:noinline
func converted[I int8 | int16 | int32 | int64 | int | uint8 | uint16 | uint32 | uint64 | uint | uintptr | degrees, F float32 | float64 | celsius](f F) I {
	return I(f)
}

//go:noinline
func integersFromFloat64(x float64) {
	fmt.Println("integers-float64", int8(x), int16(x), int32(x), int64(x), int(x), uint8(x), uint16(x), uint32(x), uint64(x), uint(x), uintptr(x), degrees(celsius(x)), "of", x)
	fmt.Println("generic-integers-float64", converted[int8](x), converted[int16](x), converted[int32](x), converted[int64](x), converted[int](x), converted[uint8](x), converted[uint16](x), converted[uint32](x), converted[uint64](x), converted[uint](x), converted[uintptr](x), converted[degrees](celsius(x)), "of", x)
}

//go:noinline
func integersFromFloat32(x float32) {
	fmt.Println("integers-float32", int8(x), int16(x), int32(x), int64(x), int(x), uint8(x), uint16(x), uint32(x), uint64(x), uint(x), uintptr(x), degrees(x), "of", x)
	fmt.Println("generic-integers-float32", converted[int8](x), converted[int16](x), converted[int32](x), converted[int64](x), converted[int](x), converted[uint8](x), converted[uint16](x), converted[uint32](x), converted[uint64](x), converted[uint](x), converted[uintptr](x), converted[degrees](x), "of", x)
}

func integers() {
	inputs := slices.Clone(edges)
	for _, width := range []int{7, 8, 15, 16, 31, 32, 63, 64, 65, 80} {
		limit := math.Ldexp(1, width)
		for _, x := range []float64{limit, limit - 1, limit + 1, limit - 0.5, limit * 1.5, math.Nextafter(limit, 0), math.Nextafter(limit, math.Inf(1)), float64(math.Nextafter32(float32(limit), 0))} {
			inputs = append(inputs, x, -x)
		}
	}
	for range 1000 {
		inputs = append(inputs, math.Ldexp(fraction()-0.5, int(bits()%70)), math.Float64frombits(bits()))
	}
	for _, x := range inputs {
		integersFromFloat64(x)
		integersFromFloat32(float32(x))
	}
}

func main() {
	library()
	arithmetic()
	complex64Edges()
	functions()
	integers()
}
