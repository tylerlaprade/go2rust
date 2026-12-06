// In a program with goroutines: a long integer expression keeps Go's
// shifts and divisions. lo>>(64-s) with s 0 is 0, a shift by the width or
// more gives 0 (or -1 for a negative signed value), and MinInt64 / -1 is
// MinInt64, as math/bits.Div64 relies on.
package main

import (
	"fmt"
	"math"
	"math/bits"
	"sync"
)

func combine(hi, lo uint64, s uint) uint64 {
	return hi<<s | lo>>(64-s) + 0
}

func mix(a, b int64, n uint) int64 {
	return a>>n + b<<n - (a/b)*3 + a%b
}

func main() {
	var wg sync.WaitGroup
	results := make([]string, 4)
	wg.Add(1)
	go func() {
		defer wg.Done()
		results[0] = fmt.Sprint(combine(5, 0xffff, 0), combine(5, 0xffff, 4))
		results[1] = fmt.Sprint(mix(-100, 7, 70), mix(math.MinInt64, -1, 1), mix(100, 7, 2))
		q, r := bits.Div64(4467570830351532031, math.MaxUint64, 13979173243358019584)
		results[2] = fmt.Sprint(q, r)
		hi, lo := bits.Mul64(math.MaxUint64, 3)
		seven, width := uint64(7), uint(64)
		results[3] = fmt.Sprint(hi, lo, uint64(1)<<63>>63+seven<<width+seven>>width)
	}()
	wg.Wait()
	for _, r := range results {
		fmt.Println(r)
	}
}
