package main

import (
	"fmt"
	"sync"
)

type Block [8]byte

// Goroutines fill blocks through pointers, sized by len and cap of the
// pointer, which are the array's length even for a nil pointer.
func main() {
	blocks := make([]*Block, 3)
	for i := range blocks {
		blocks[i] = new(Block)
	}
	var wg sync.WaitGroup
	for i, b := range blocks {
		wg.Add(1)
		go func(i int, b *Block) {
			defer wg.Done()
			for j := 0; j < cap(b); j++ {
				b[j] = byte(i*cap(b) + j)
			}
		}(i, b)
	}
	wg.Wait()
	var none *Block
	fmt.Println(blocks[2][7], len(blocks[0]), cap(blocks[1]), cap(none))
}
