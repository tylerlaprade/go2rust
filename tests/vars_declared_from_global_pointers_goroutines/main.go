// In a program with goroutines: var enc = fixedEncoding of a package-level
// pointer is a pointer variable, the handle with no cell of its own:
// assigning another pointer to it and comparing it with the global work, as
// compress/flate's writeBlock does with fixedLiteralEncoding. enc := and
// var enc *T = are the same.
package main

import (
	"fmt"
	"sync"
)

type encoder struct{ codes []int }

func newEncoder(n int) *encoder { return &encoder{codes: []int{n, n + 1}} }

var fixedEncoding = newEncoder(1)

type writer struct{ enc *encoder }

func (w *writer) pick(dynamic bool) []int {
	enc := fixedEncoding
	var typed *encoder = fixedEncoding
	var untyped = fixedEncoding
	if typed != untyped {
		fmt.Println("differ")
	}
	if dynamic {
		enc = w.enc
	}
	if enc == fixedEncoding {
		fmt.Println("fixed")
	}
	return enc.codes
}

func main() {
	var wg sync.WaitGroup
	wg.Add(1)
	go func() { defer wg.Done() }()
	wg.Wait()
	w := &writer{enc: newEncoder(7)}
	fmt.Println(w.pick(false), w.pick(true))
}
