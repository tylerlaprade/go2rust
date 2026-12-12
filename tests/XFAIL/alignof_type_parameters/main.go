// unsafe.Alignof of a value whose type mentions a type parameter is
// known only for each type argument (Go's test/typeparam/issue47716.go).
package main

import (
	"fmt"
	"unsafe"
)

type pair[T any] struct {
	flag bool
	v    T
}

func align[T any](x T) uintptr {
	return unsafe.Alignof(x)
}

func alignPair[T any](p pair[T]) (uintptr, uintptr) {
	return unsafe.Alignof(p), unsafe.Alignof(p.v)
}

func main() {
	fmt.Println(align(int8(1)), align(int16(1)), align(1), align("s"), align(true))
	fmt.Println(align([]int{}), align(map[int]int{}), align(complex64(1)), align(complex(1, 2)))
	fmt.Println(align(struct {
		a bool
		b int32
	}{}), align([3]uint16{}), align(any(1)), align(&struct{}{}), align(struct{}{}))
	fmt.Println(alignPair(pair[byte]{}))
	fmt.Println(alignPair(pair[float64]{}))
}
