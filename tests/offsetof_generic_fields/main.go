// unsafe.Offsetof of a field of a generic struct is Go's offset for
// each type argument (Go's test/typeparam/issue47716.go and
// test/fixedbugs/issue53137.go).
package main

import (
	"fmt"
	"unsafe"
)

type Tstruct[T any] struct {
	f1 T
	f2 int
}

func (r *Tstruct[T]) offset() uintptr {
	return unsafe.Offsetof(r.f2)
}

type inner[T any] struct {
	flag bool
	v    T
}

type outer[T any] struct {
	a byte
	inner[T]
	z int16
}

func offsets[T any]() (uintptr, uintptr, uintptr, uintptr) {
	var o outer[T]
	return unsafe.Offsetof(o.inner), unsafe.Offsetof(o.v), unsafe.Offsetof(o.z), unsafe.Sizeof(o)
}

func main() {
	fmt.Println((&Tstruct[int8]{}).offset(), (&Tstruct[string]{}).offset(), (&Tstruct[[3]int16]{}).offset())
	fmt.Println(offsets[byte]())
	fmt.Println(offsets[int32]())
	fmt.Println(offsets[complex128]())
	fmt.Println(offsets[struct{}]())
}
