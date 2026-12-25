package main

import (
	"bytes"
	"compress/flate"
	"fmt"
	"go/constant"
	"go/token"
	"hash/fnv"
	"math"
	"math/cmplx"
	"math/rand"
	randv2 "math/rand/v2"
)

var moreComplexes = []struct {
	name string
	f    func(complex128) complex128
}{
	{"cmplx.Acosh", cmplx.Acosh}, {"cmplx.Asinh", cmplx.Asinh}, {"cmplx.Atanh", cmplx.Atanh}, {"cmplx.Cosh", cmplx.Cosh},
	{"cmplx.Cot", cmplx.Cot}, {"cmplx.Log10", cmplx.Log10}, {"cmplx.Sinh", cmplx.Sinh},
}

func library() {
	complexFunctions()
	bessel()
	randomNumbers()
	compression()
	constants()
}

func complexFunctions() {
	parts := append([]float64{0x1p-30, 1e-5, -1e-5, 20, -20, 300, 1e7}, edges...)
	inputs := []complex128{}
	for _, x := range parts {
		for _, y := range parts {
			inputs = append(inputs, complex(x, y))
		}
	}
	for range 2000 {
		x, y := fraction(), fraction()
		inputs = append(inputs, complex(x*16-8, y*8-4), complex(x-0.5, y-0.5), complex(x*1e-4, math.Pi*(y*4-2)))
	}
	for _, z := range inputs {
		for _, c := range complexes {
			fmt.Println(c.name, c.f(z), "of", z)
		}
		for _, c := range moreComplexes {
			fmt.Println(c.name, c.f(z), "of", z)
		}
		r, angle := cmplx.Polar(z)
		fmt.Println("cmplx.Polar", r, angle, cmplx.Rect(r, angle), "of", z)
		w := inputs[bits()%uint64(len(inputs))]
		fmt.Println("cmplx.Pow", cmplx.Pow(z, w), "of", z, w)
		fmt.Println("complex-arithmetic", z*w, z/w, z*w+z, "of", z, w)
	}
}

func bessel() {
	inputs := append([]float64{0x1p-30, 0x1p-20, 1e-3, 1.9999, 2.0001, 7.9, 8.1, 1e3, 1e18, 0x1p302, 0x1p303}, edges...)
	for range 300 {
		x := fraction()
		inputs = append(inputs, x, x*4, x*60, x*-60, x*2000)
	}
	for _, x := range inputs {
		for _, n := range []int{0, 1, -1, 2, 3, -3, 10, 33, 34, 50, -51, 200} {
			fmt.Println("Jn-Yn", math.Jn(n, x), math.Yn(n, x), "of", n, x)
		}
	}
}

func randomNumbers() {
	old := rand.New(rand.NewSource(7))
	pcg := randv2.New(randv2.NewPCG(1, 2))
	for range 20000 {
		fmt.Println("rand", old.ExpFloat64(), old.NormFloat64(), old.Float32(), "rand/v2", pcg.ExpFloat64(), pcg.NormFloat64(), pcg.Float32())
	}
	for _, s := range []float64{1.01, 1.5, 3, 7.25} {
		for _, v := range []float64{1, 1.7, 40} {
			zipf := rand.NewZipf(old, s, v, 1<<20)
			zipf2 := randv2.NewZipf(pcg, s, v, 1<<40)
			for range 500 {
				fmt.Println("zipf", zipf.Uint64(), zipf2.Uint64(), "of", s, v)
			}
		}
	}
}

func compression() {
	for size := 1; size < 1<<18; size = size*3 + 1 {
		for _, spread := range []uint64{2, 5, 40, 256} {
			data := make([]byte, size)
			for i := range data {
				data[i] = byte(bits() % (1 + bits()%spread))
			}
			for level := flate.HuffmanOnly; level <= flate.BestCompression; level++ {
				var b bytes.Buffer
				w, err := flate.NewWriter(&b, level)
				if err != nil {
					panic(err)
				}
				for part := data; len(part) > 0; {
					n := min(len(part), 1+int(bits()%50000))
					w.Write(part[:n])
					part = part[n:]
				}
				w.Close()
				sum := fnv.New64a()
				sum.Write(b.Bytes())
				fmt.Println("flate", b.Len(), sum.Sum64(), "of", size, spread, level)
			}
		}
	}
}

func constants() {
	for _, text := range []string{"1e1000", "3.7e-2000", "9.99e+99999", "1.5", "0x1.8p5000", "7e-400", "123456789e600"} {
		for _, by := range []string{"3", "0.7", "11e500"} {
			x, y := constant.MakeFromLiteral(text, token.FLOAT, 0), constant.MakeFromLiteral(by, token.FLOAT, 0)
			fmt.Println("constant", x, constant.BinaryOp(x, token.MUL, y), constant.BinaryOp(x, token.QUO, y))
		}
	}
}
