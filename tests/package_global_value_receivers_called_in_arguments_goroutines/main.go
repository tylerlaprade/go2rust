// binary.LittleEndian.PutUint64(b, binary.LittleEndian.Uint64(a)) and
// the same on a variable of this package, in goroutines.
package main

import (
	"encoding/binary"
	"fmt"
	"sync"
)

type Codec struct {
	Name  string
	Shift uint
}

func (c Codec) Encode(v uint32) uint32 { return v<<c.Shift | 1 }
func (c Codec) Decode(v uint32) uint32 { return v >> c.Shift }

var Default = Codec{"default", 2}

func main() {
	words := make([][8]byte, 3)
	sums := make([]uint32, 3)
	var wg sync.WaitGroup
	for i := range words {
		wg.Add(1)
		go func() {
			defer wg.Done()
			src := [8]byte{byte(i), 1, 2, 3, 4, 5, 6, 7}
			var word [8]byte
			binary.LittleEndian.PutUint64(word[:], binary.LittleEndian.Uint64(src[:]))
			binary.BigEndian.PutUint64(word[:], binary.BigEndian.Uint64(word[:])+1)
			words[i] = word
			sums[i] = Default.Decode(Default.Encode(uint32(i * 10)))
		}()
	}
	wg.Wait()
	fmt.Println(words, sums)
}
