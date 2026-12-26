package main

import (
	"fmt"
	"math/big"
	"os"
	"strings"
	_ "unsafe"
)

func triple(n int, s string) (string, int) {
	return strings.Repeat(s, 3), n * 3
}

func thrice(n int, s string) (string, int)

//go:linkname nanotime runtime.nanotime
func nanotime() int64

func main() {
	fmt.Println(thrice(14, "go"))
	fmt.Println(processID() == os.Getpid())
	before := nanotime()
	fmt.Println(before > 0, nanotime() >= before)

	x := big.NewInt(1)
	for i := range 200 {
		x.Mul(x, big.NewInt(int64(i)*1_000_003+7))
		x.Lsh(x, uint(i%67))
		x.Sub(x, big.NewInt(int64(i)))
	}
	y := new(big.Int).Rsh(x, 129)
	q, r := new(big.Int).QuoRem(x, y, new(big.Int))
	fmt.Println(x.BitLen(), y.BitLen(), q, r.BitLen())
	fmt.Println(new(big.Int).Add(new(big.Int).Mul(q, y), r).Cmp(x))
	fmt.Println(new(big.Int).Exp(big.NewInt(3), x, new(big.Int).Sub(new(big.Int).Lsh(big.NewInt(1), 521), big.NewInt(1))))
	fmt.Println(new(big.Int).Sqrt(y))
}
