// Untyped constant map keys take the map's key type, with goroutines.
package main

import (
	"fmt"
	"sync"
)

const (
	EOF = -(iota + 1)
	Ident
)

var names = map[rune]string{EOF: "EOF", Ident: "Ident"}

func main() {
	var mu sync.Mutex
	seen := map[int16]int{}
	var wg sync.WaitGroup
	for _, k := range []rune{EOF, Ident, EOF} {
		wg.Add(1)
		go func(k rune) {
			defer wg.Done()
			mu.Lock()
			seen[int16(k)]++
			mu.Unlock()
		}(k)
	}
	wg.Wait()
	fmt.Println(names[EOF], names[Ident], seen[EOF], seen[Ident])
}
