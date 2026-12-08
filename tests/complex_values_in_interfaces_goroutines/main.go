// Complex numbers held in interfaces compare, key maps and copy as Go's do.
package main

import (
	"fmt"
	"sync"
)

func equal(x, y interface{}) bool { return x == y }

func kind(v any) string {
	switch c := v.(type) {
	case complex64:
		return fmt.Sprint("c64 ", real(c))
	case complex128:
		return fmt.Sprint("c128 ", imag(c))
	}
	return "other"
}

func main() {
	var a any = complex(1, 2)
	b := a
	fmt.Println(a == complex(1, 2), a == b, a, equal(3+4i, complex(3, 4)), equal(complex64(1), complex64(1)))
	fmt.Println(equal(complex64(1), complex128(1)), equal(0x1p-2i, complex(0, 0.25)))
	m := map[any]int{1i: 5, complex64(2): 6}
	fmt.Println(m[1i], m[complex64(2)], m[complex128(2)], len(m))
	fmt.Println(kind(a), kind(complex64(3)), kind(4))
	vals := []any{1 + 1i, 2.5, 1 + 1i}
	fmt.Println(vals[0] == vals[2], vals[0] == vals[1])

	var mu sync.Mutex
	var wg sync.WaitGroup
	seen := map[any]int{}
	for i := range 4 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			mu.Lock()
			seen[complex(float64(i%2), 1)]++
			mu.Unlock()
		}()
	}
	wg.Wait()
	fmt.Println(seen[complex(0, 1)], seen[complex(1, 1)])
}
