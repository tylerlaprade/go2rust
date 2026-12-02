package main

import "fmt"

// Named complex constants, untyped (whose default type is complex128),
// typed, and declared in a function.

const I = 6i

const Magic = 1 + 2i

const Small complex64 = 1.5 - 0.5i

const (
	Unit complex128 = 1
	Both            = Magic * I
)

func main() {
	const local = 2 + 3i
	var c complex128 = I
	fmt.Println(I, Magic, Small, Unit, Both, local)
	fmt.Println(c*Magic, real(Magic), imag(Small), Magic == 1+2i)
}
