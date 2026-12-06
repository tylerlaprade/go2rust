// In a program with goroutines: math/rand/v2 translated from source, a PCG
// and a ChaCha8 source per goroutine give Go's own sequences, and the
// top-level functions, safe for concurrent use, stay in range.
package main

import (
	"fmt"
	"math/rand/v2"
	"sync"
)

func main() {
	draws := make([][]uint64, 4)
	inRange := make([]bool, 4)
	var wg sync.WaitGroup
	for i := range draws {
		wg.Add(1)
		go func() {
			defer wg.Done()
			var r *rand.Rand
			if i%2 == 0 {
				r = rand.New(rand.NewPCG(uint64(i), 7))
			} else {
				r = rand.New(rand.NewChaCha8([32]byte{byte(i)}))
			}
			for j := 0; j < 3; j++ {
				draws[i] = append(draws[i], r.Uint64N(1000))
			}
			ok := true
			for j := 0; j < 50; j++ {
				if n := rand.IntN(5); n < 0 || n >= 5 {
					ok = false
				}
			}
			inRange[i] = ok
		}()
	}
	wg.Wait()
	for i, d := range draws {
		fmt.Println(i, d, inRange[i])
	}
}
