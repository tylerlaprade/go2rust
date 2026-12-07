// m[name] in goroutines that each capture the range variable name: the
// goroutine's copy of name is the key.
package main

import (
	"fmt"
	"sync"
)

func main() {
	stock := map[string]int{"pen": 2, "cup": 5}
	names := []string{"pen", "cup", "ink"}
	out := make([]string, len(names))
	var wg sync.WaitGroup
	for i, name := range names {
		wg.Add(1)
		go func() {
			defer wg.Done()
			if n, ok := stock[name]; ok {
				out[i] = fmt.Sprintf("%s:%d", name, n)
			} else {
				out[i] = name + ":none"
			}
		}()
	}
	wg.Wait()
	fmt.Println(out)
}
