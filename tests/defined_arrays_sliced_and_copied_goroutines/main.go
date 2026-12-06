// A defined array type, type Hash [8]byte, sliced and copied into from
// goroutines: each fills its own Hash through h[:] and a record's field.
package main

import (
	"crypto/sha256"
	"fmt"
	"sync"
)

type Hash [8]byte

func (h Hash) String() string { return fmt.Sprintf("%x", h[:4]) }

func (h *Hash) SetPrefix(p string) int { return copy(h[:], p) }

type Record struct {
	ID  Hash
	Sum Hash
}

var Zero Hash

func sum(data string) Hash {
	full := sha256.Sum256([]byte(data))
	var h Hash
	copy(h[:], full[:])
	return h
}

func main() {
	words := []string{"a", "bb", "ccc"}
	recs := make([]Record, len(words))
	var mu sync.Mutex
	var wg sync.WaitGroup
	for i, w := range words {
		wg.Add(1)
		go func() {
			defer wg.Done()
			var r Record
			r.ID.SetPrefix(w)
			s := r.ID[4:]
			s[0] = byte('0' + i)
			full := sum(w)
			copy(r.Sum[:], full[:])
			mu.Lock()
			copy(Zero[i:i+1], "z")
			mu.Unlock()
			recs[i] = r
		}()
	}
	wg.Wait()
	for _, r := range recs {
		fmt.Println(r.ID[:5], r.Sum, r)
	}
	fmt.Println(Zero[:3])
}
