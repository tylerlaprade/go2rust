// []byte(n) and Name(b) of a defined string type, in goroutines.
package main

import (
	"fmt"
	"sync"
)

type Name string
type Bytes []byte

func main() {
	names := []Name{"ann", "bob", "cy"}
	out := make([]Name, len(names))
	var wg sync.WaitGroup
	for i, n := range names {
		wg.Add(1)
		go func(i int, n Name) {
			defer wg.Done()
			b := Bytes(n)
			raw := []byte(n)
			b[0] -= 32
			out[i] = Name(b) + Name(raw[1:])
		}(i, n)
	}
	wg.Wait()
	fmt.Println(out)
}
