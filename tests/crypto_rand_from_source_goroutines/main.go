// In a program with goroutines: crypto/rand translated from source, over the system's randomness: Read,
// Reader through io.ReadFull, Text, Int below a bound and Prime of a size.
// The values differ from run to run, so only their shape shows.
package main

import (
	"bytes"
	"crypto/rand"
	"fmt"
	"io"
	"math/big"
	"strings"
	"sync"
)

func main() {
	key := make([]byte, 32)
	n, err := rand.Read(key)
	fmt.Println(n, err)

	a, b := make([]byte, 16), make([]byte, 16)
	_, errA := io.ReadFull(rand.Reader, a)
	_, errB := io.ReadFull(rand.Reader, b)
	fmt.Println(errA, errB, !bytes.Equal(a, b))

	text := rand.Text()
	alphabet := "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567"
	ok := len(text) == 26
	for _, r := range text {
		if !strings.ContainsRune(alphabet, r) {
			ok = false
		}
	}
	fmt.Println(ok)

	max := big.NewInt(1000)
	inRange := true
	for i := 0; i < 50; i++ {
		v, err := rand.Int(rand.Reader, max)
		if err != nil || v.Sign() < 0 || v.Cmp(max) >= 0 {
			inRange = false
		}
	}
	fmt.Println(inRange)

	p, err := rand.Prime(rand.Reader, 64)
	fmt.Println(err, p.BitLen(), p.ProbablyPrime(20))

	keys := make([][]byte, 4)
	var wg sync.WaitGroup
	for i := range keys {
		wg.Add(1)
		go func() {
			defer wg.Done()
			keys[i] = make([]byte, 8)
			rand.Read(keys[i])
		}()
	}
	wg.Wait()
	distinct := 0
	for i, k := range keys {
		if i == 0 || !bytes.Equal(k, keys[i-1]) {
			distinct++
		}
	}
	fmt.Println(distinct)
}
