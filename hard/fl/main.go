package main

import (
	"fmt"
	"math"
	"math/cmplx"
)

func axpy(a, b, c float64) float64 { return a*b + c }

var seed uint64 = 1

func rnd() float64 {
	seed ^= seed << 13
	seed ^= seed >> 7
	seed ^= seed << 17
	return float64(seed>>11) / (1 << 53)
}

func main() {
	f := axpy
	if rnd() > 2 {
		f = nil
	}
	fmt.Println("axpy", axpy(0.1, 10, -1), f(0.1, 10, -1))
	one := map[string]func(float64) float64{
		"Sin": math.Sin, "Cos": math.Cos, "Tan": math.Tan, "Exp": math.Exp, "Log": math.Log, "Log2": math.Log2, "Log10": math.Log10,
		"Atan": math.Atan, "Asin": math.Asin, "Sinh": math.Sinh, "Tanh": math.Tanh, "Cbrt": math.Cbrt, "Sqrt": math.Sqrt, "Gamma": math.Gamma, "Erf": math.Erf,
		"Log1p": math.Log1p, "Expm1": math.Expm1, "Exp2": math.Exp2,
		"Cosh": math.Cosh, "Acos": math.Acos, "Asinh": math.Asinh, "Atanh": math.Atanh, "Acosh1": func(x float64) float64 { return math.Acosh(1 + x) },
		"Erfc": math.Erfc, "Erfinv": math.Erfinv, "J0": math.J0, "J1": math.J1, "Y0": math.Y0, "Y1": math.Y1, "Trunc": math.Trunc, "Round": math.Round,
		"Lgamma": func(x float64) float64 { v, _ := math.Lgamma(x); return v },
	}
	for _, name := range []string{"Sin", "Cos", "Tan", "Exp", "Exp2", "Expm1", "Log", "Log2", "Log10", "Log1p", "Atan", "Asin", "Sinh", "Tanh", "Cbrt", "Sqrt", "Gamma", "Erf",
		"Cosh", "Acos", "Asinh", "Atanh", "Acosh1", "Erfc", "Erfinv", "J0", "J1", "Y0", "Y1", "Trunc", "Round", "Lgamma"} {
		for range 1000 {
			x := rnd() * 0.99
			fmt.Println(name, one[name](x))
			fmt.Println(name+"Wide", one[name]((x-0.5)*100))
			fmt.Println(name+"Huge", one[name](x*1e10))
		}
	}
	for range 1000 {
		x, y := rnd()*10, rnd()*3
		fmt.Println("Pow", math.Pow(x, y))
		fmt.Println("Hypot", math.Hypot(x, y))
		fmt.Println("Atan2", math.Atan2(x, y))
		fmt.Println("cmplxMul", complex(x, y)*complex(y, x+1))
		fmt.Println("cmplxExp", cmplx.Exp(complex(y, x)))
	}
	for range 1000 {
		a, b, c := float32(rnd()*10), float32(rnd()*10), float32(rnd()-5)
		fmt.Println("float32", a*b+c, a*b-c, c-a*b, a/b*c)
		fmt.Println("float32sum", float64(a)*float64(b)+float64(c), math.Sqrt(float64(a*b)))
		fmt.Println("Mod", math.Mod(float64(a)*100, float64(b)), math.Remainder(float64(a)*100, float64(b)))
		fmt.Println("FMA", math.FMA(float64(a), float64(b), float64(c)))
		fmt.Println("Pow2", math.Pow(float64(c), 3), math.Pow(float64(a), float64(c)), math.Pow10(int(a)))
		s, co := math.Sincos(float64(a) * 1000)
		fmt.Println("Sincos", s, co)
		z := complex(float64(a), float64(c))
		fmt.Println("cmplx", z/complex(float64(b), 1), cmplx.Sqrt(z), cmplx.Abs(z), cmplx.Log(z), cmplx.Sin(z), cmplx.Pow(z, z/10))
	}
	x, y, z := 1.0, 1.0, 1.0
	for i := range 5000 {
		x, y, z = x+0.01*(10*(y-x)), y+0.01*(x*(28-z)-y), z+0.01*(x*y-8.0/3*z)
		if i%50 == 0 {
			fmt.Println("lorenz", x, y, z)
		}
	}
	for range 1000 {
		var xs [20]float64
		sum := 0.0
		for i := range xs {
			xs[i] = rnd() * 100
			sum += xs[i]
		}
		mean, sq, wsum := sum/20, 0.0, 0.0
		for i, x := range xs {
			sq += (x - mean) * (x - mean)
			wsum += x * float64(i)
		}
		fmt.Println("mean", mean)
		fmt.Println("stddev", math.Sqrt(sq/20))
		fmt.Printf("stddev2 %.2f\n", math.Sqrt(sq/20))
		fmt.Println("dot", wsum)
		fmt.Println("celsius", xs[0]*9/5+32)
		fmt.Printf("celsius2 %.2f\n", xs[0]*9/5+32)
		fmt.Println("price", xs[1]*1.0825+4.99)
		fmt.Println("distance", math.Sqrt((xs[0]-xs[1])*(xs[0]-xs[1])+(xs[2]-xs[3])*(xs[2]-xs[3])))
	}
}
