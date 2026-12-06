// case any in a type switch matches every value but nil, in goroutines.
package main

import (
	"fmt"
	"sync"
)

func kind(i interface{}) string {
	switch i.(type) {
	case int:
		return "int"
	case any:
		return "any"
	}
	return "nil"
}

func main() {
	values := []any{1, "x", nil, 2.5}
	out := make([]string, len(values))
	var wg sync.WaitGroup
	for i, v := range values {
		wg.Add(1)
		go func(i int, v any) {
			defer wg.Done()
			out[i] = kind(v)
		}(i, v)
	}
	wg.Wait()
	fmt.Println(out)
}
