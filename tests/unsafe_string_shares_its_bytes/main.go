// unsafe.String makes a string of the bytes where they are, without
// copying them or reading them: a later write to the bytes shows in the
// string, and a string at the top of the address space can be made
// (Go's test/unsafebuiltins.go).
package main

import (
	"fmt"
	"unsafe"
)

func main() {
	b := []byte("hello")
	s := unsafe.String(&b[0], len(b))
	b[0] = 'j'
	fmt.Println(s, len(s))

	t := unsafe.String(unsafe.SliceData(b[1:]), 3)
	b[2] = 'L'
	fmt.Println(t)

	last := (*byte)(unsafe.Pointer(^uintptr(0)))
	u := unsafe.String(last, 1)
	fmt.Println(len(u))
	defer func() { fmt.Println("recovered:", recover()) }()
	_ = unsafe.String(last, 2)
}
