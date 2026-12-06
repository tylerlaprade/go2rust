// In a program with goroutines: crypto/md5, crypto/sha1, crypto/sha512 and crypto/subtle translated from
// source: the Sum functions, a hash.Hash written in parts with io.WriteString
// and fmt.Fprintf, and constant-time comparison. Their generic Go block
// functions are the ones a purego build uses.
package main

import (
	"crypto/md5"
	"crypto/sha1"
	"crypto/sha512"
	"crypto/subtle"
	"encoding/hex"
	"fmt"
	"io"
	"sync"
)

func main() {
	data := []byte("The quick brown fox jumps over the lazy dog")
	fmt.Printf("%x\n", md5.Sum(data))
	fmt.Printf("%x\n", sha1.Sum(data))
	fmt.Printf("%x\n", sha512.Sum512(data))
	fmt.Printf("%x\n", sha512.Sum384(data))
	fmt.Printf("%x\n", sha512.Sum512_256(data))
	h := md5.New()
	io.WriteString(h, "part one ")
	io.WriteString(h, "part two")
	fmt.Println(hex.EncodeToString(h.Sum(nil)), h.Size(), h.BlockSize())
	s := sha1.New()
	for i := 0; i < 100; i++ {
		fmt.Fprintf(s, "line %d\n", i)
	}
	fmt.Printf("%x %d\n", s.Sum(nil), s.Size())
	a, b := md5.Sum([]byte("x")), md5.Sum([]byte("x"))
	fmt.Println(subtle.ConstantTimeCompare(a[:], b[:]), subtle.ConstantTimeCompare(a[:], data[:16]), subtle.ConstantTimeByteEq(3, 3))

	sums := make([]string, 3)
	var wg sync.WaitGroup
	for i := range sums {
		wg.Add(1)
		go func() {
			defer wg.Done()
			h := sha512.New()
			fmt.Fprintf(h, "worker %d", i)
			sums[i] = hex.EncodeToString(h.Sum(nil))[:16]
		}()
	}
	wg.Wait()
	fmt.Println(sums)
}
