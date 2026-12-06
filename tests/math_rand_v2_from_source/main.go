// math/rand/v2 translated from source: the sequences of a PCG and a
// ChaCha8 source are Go's own, through Rand's methods, Perm, Shuffle, the
// normal, exponential and Zipf distributions and ChaCha8's Read; N and the
// other top-level functions draw from the runtime's randomness, so only
// their ranges show.
package main

import (
	"fmt"
	"math/rand/v2"
)

func main() {
	r := rand.New(rand.NewPCG(1, 2))
	fmt.Println(r.IntN(100), r.Int64N(1<<40), r.Uint64(), r.Uint32(), r.Int32N(7))
	fmt.Printf("%.6f %.6f %.6f %.6f\n", r.Float64(), r.Float32(), r.NormFloat64(), r.ExpFloat64())
	fmt.Println(r.Perm(6))
	words := []string{"a", "b", "c", "d", "e"}
	r.Shuffle(len(words), func(i, j int) { words[i], words[j] = words[j], words[i] })
	fmt.Println(words)

	c := rand.New(rand.NewChaCha8([32]byte{1, 2, 3}))
	fmt.Println(c.IntN(1000), c.Int64N(1<<40), c.Uint64())
	seq := rand.NewChaCha8([32]byte{9})
	buf := make([]byte, 12)
	n, err := seq.Read(buf)
	fmt.Println(n, err, buf)
	for i := 0; i < 40; i++ {
		seq.Uint64()
	}
	fmt.Println(seq.Uint64())

	z := rand.NewZipf(rand.New(rand.NewPCG(3, 4)), 1.5, 2, 20)
	fmt.Println(z.Uint64(), z.Uint64(), z.Uint64())

	inRange := true
	for i := 0; i < 100; i++ {
		s := rand.N(int32(50))
		d := rand.N(uint8(200))
		x := rand.IntN(10)
		f := rand.Float64()
		if s < 0 || s >= 50 || d >= 200 || x < 0 || x >= 10 || f < 0 || f >= 1 {
			inRange = false
		}
	}
	p := rand.Perm(4)
	sum := 0
	for _, v := range p {
		sum += v
	}
	fmt.Println(inRange, len(p), sum)
}
