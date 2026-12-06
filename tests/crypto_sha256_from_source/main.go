// crypto/sha256 is translated from source: Sum256 and Sum224 give fixed
// arrays, New and New224 give a hash.Hash that writes in pieces, appends
// its sum to a slice and resets, as Go's does.
package main

import (
	"crypto/sha256"
	"encoding/hex"
	"fmt"
	"hash"
)

func digest(h hash.Hash, parts ...string) string {
	for _, p := range parts {
		h.Write([]byte(p))
	}
	return hex.EncodeToString(h.Sum(nil))
}

func main() {
	sum := sha256.Sum256([]byte("hello"))
	fmt.Println(hex.EncodeToString(sum[:]), len(sum), sum[0])
	fmt.Printf("%x\n", sha256.Sum224([]byte("hello")))
	fmt.Println(digest(sha256.New(), "hel", "lo") == hex.EncodeToString(sum[:]))
	fmt.Println(digest(sha256.New224(), "hello"))

	h := sha256.New()
	fmt.Println(h.Size(), h.BlockSize(), sha256.Size, sha256.BlockSize)
	h.Write([]byte("abc"))
	fmt.Printf("%x\n", h.Sum([]byte("prefix:")))
	h.Reset()
	fmt.Printf("%x\n", h.Sum(nil))

	big := make([]byte, 1000)
	for i := range big {
		big[i] = byte(i)
	}
	a := sha256.Sum256(big)
	b := sha256.Sum256(big[:999])
	fmt.Printf("%x\n", a)
	fmt.Println(a == b, a == sha256.Sum256(big))
}
