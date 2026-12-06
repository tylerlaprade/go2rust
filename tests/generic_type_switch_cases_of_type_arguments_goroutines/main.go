// case T with T a type argument that another case also names, in
// goroutines.
package main

import (
	"fmt"
	"sync"
)

func f[T any](i interface{}) string {
	switch i.(type) {
	case T:
		return "T"
	case int:
		return "int"
	}
	return "other"
}

func main() {
	var wg sync.WaitGroup
	out := make([]string, 3)
	wg.Add(3)
	go func() { defer wg.Done(); out[0] = f[int](1) }()
	go func() { defer wg.Done(); out[1] = f[any](1) }()
	go func() { defer wg.Done(); out[2] = f[string](1) }()
	wg.Wait()
	fmt.Println(out)
}
