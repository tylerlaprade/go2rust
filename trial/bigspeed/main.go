package main

import (
	"crypto/rand"
	"crypto/rsa"
	"fmt"
	"math/big"
	"time"
)

func number(words int, seed uint64) *big.Int {
	b := make([]byte, words*8)
	for i := range b {
		seed = seed*6364136223846793005 + 1442695040888963407
		b[i] = byte(seed >> 56)
	}
	return new(big.Int).SetBytes(b)
}

func measure(name string, f func()) {
	best := time.Hour
	for range 7 {
		n, start := 0, time.Now()
		for time.Since(start) < 60*time.Millisecond {
			f()
			n++
		}
		best = min(best, time.Since(start)/time.Duration(n))
	}
	fmt.Println(name, best.Nanoseconds())
}

func main() {
	a, b, m, r := number(8, 1), number(8, 2), number(32, 3), new(big.Int)
	m.SetBit(m, 0, 1)
	x, y := number(2000, 4), number(2000, 5)
	product := new(big.Int).Mul(x, y)
	text := x.String()
	key, err := rsa.GenerateKey(rand.Reader, 2048)
	if err != nil {
		panic(err)
	}
	c := number(31, 6)
	measure("add 8 words", func() { r.Add(a, b) })
	measure("add 2000 words", func() { r.Add(x, y) })
	measure("shift 2000 words", func() { r.Rsh(x, 13) })
	measure("mul 8 words", func() { r.Mul(a, b) })
	measure("mul 32 words", func() { r.Mul(m, c) })
	measure("mul 2000 words", func() { r.Mul(x, y) })
	measure("quo 4000 by 2000 words", func() { r.Quo(product, x) })
	measure("exp 32 words", func() { r.Exp(c, key.D, m) })
	measure("text 2000 words", func() { _ = x.String() })
	measure("parse 2000 words", func() { r.SetString(text, 10) })
	measure("prime", func() { m.ProbablyPrime(1) })
}
