// In a program with goroutines: string(a) == string(b) and the other
// comparisons of []byte converted to string, with each other or with a
// string, compare the bytes, which need not be UTF-8: hash sums, a defined
// []byte type, and bytes.Equal, Compare and HasPrefix, which compare that way.
package main

import (
	"bytes"
	"crypto/sha256"
	"fmt"
	"sync"
)

type Blob []byte

func main() {
	a := sha256.Sum256([]byte("a"))
	b := sha256.Sum256([]byte("b"))
	a2 := sha256.Sum256([]byte("a"))
	fmt.Println(bytes.Equal(a[:], b[:]), bytes.Equal(a[:], a2[:]))
	x := []byte{0xff, 0x00, 0x80}
	y := []byte{0xff, 0x00, 0x81}
	fmt.Println(string(x) == string(y), string(x) != string(y), string(x) < string(y), string(y) >= string(x))
	var p, q Blob = Blob{0xc3, 0x28}, Blob{0xc3, 0x28}
	fmt.Println(string(p) == string(q), bytes.Compare(x, y), bytes.HasPrefix(y, []byte{0xff}))
	fmt.Println(string(x) == "plain", "plain" != string(p), string([]byte("ok")) == "ok")

	sums := make([][32]byte, 4)
	var wg sync.WaitGroup
	for i := range sums {
		wg.Add(1)
		go func() {
			defer wg.Done()
			sums[i] = sha256.Sum256([]byte{byte(i % 2)})
		}()
	}
	wg.Wait()
	fmt.Println(string(sums[0][:]) == string(sums[2][:]), string(sums[0][:]) == string(sums[1][:]))
}
