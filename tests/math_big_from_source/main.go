// math/big is translated from source: Int arithmetic, exponentiation,
// primality, base conversions, modular inverse, GCD, square root, bit
// operations, truncated and Euclidean division, and Rat arithmetic and
// conversions, as Go computes them.
package main

import (
	"fmt"
	"math/big"
)

func fib(n int) *big.Int {
	a, b := big.NewInt(0), big.NewInt(1)
	for i := 0; i < n; i++ {
		a.Add(a, b)
		a, b = b, a
	}
	return a
}

func main() {
	f := new(big.Int).MulRange(1, 25)
	fmt.Println(f.String(), f.Sign(), len(f.Text(2)))
	fmt.Println(fib(100).String())
	p := new(big.Int).Exp(big.NewInt(2), big.NewInt(127), nil)
	p.Sub(p, big.NewInt(1))
	fmt.Println(p.String(), p.ProbablyPrime(20))
	x, _ := new(big.Int).SetString("deadbeefcafebabe1234", 16)
	fmt.Println(x.String(), x.Text(16), x.Text(36))
	m := big.NewInt(1000000007)
	inv := new(big.Int).ModInverse(big.NewInt(12345), m)
	fmt.Println(inv.String(), new(big.Int).Mod(new(big.Int).Mul(inv, big.NewInt(12345)), m).String())
	g := new(big.Int).GCD(nil, nil, big.NewInt(462), big.NewInt(1071))
	fmt.Println(g.String(), new(big.Int).Sqrt(big.NewInt(1000000)).String())
	n := new(big.Int).Neg(x)
	fmt.Println(n.String(), n.Cmp(x), new(big.Int).Abs(n).Cmp(x), new(big.Int).Lsh(big.NewInt(3), 70).String(), new(big.Int).Rsh(x, 40).String())
	fmt.Println(new(big.Int).And(x, big.NewInt(0xffff)).String(), new(big.Int).Xor(big.NewInt(12), big.NewInt(10)).String())
	q, r := new(big.Int).QuoRem(big.NewInt(-17), big.NewInt(5), new(big.Int))
	d, md := new(big.Int).DivMod(big.NewInt(-17), big.NewInt(5), new(big.Int))
	fmt.Println(q.String(), r.String(), d.String(), md.String())
	r1 := big.NewRat(3, 4)
	r2 := big.NewRat(-5, 6)
	sum := new(big.Rat).Add(r1, r2)
	prod := new(big.Rat).Mul(r1, r2)
	fmt.Println(sum.String(), prod.String(), sum.FloatString(4), new(big.Rat).Quo(r1, r2).RatString(), sum.Cmp(prod))
	z, ok := new(big.Rat).SetString("22/7")
	fl, exact := z.Float64()
	fmt.Println(z.String(), ok, fl, exact)
	fmt.Println(x, r1)
	fmt.Printf("%v %s %d\n", p, f, big.NewInt(42))
}
