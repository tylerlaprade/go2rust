package main

import (
	"fmt"
	"math/bits"
	"os"
	"reflect"
	"runtime"
	_ "unsafe"

	"go2rust/tests/XFAIL/linked_variables/counts"
)

type bounds struct{ from, to int }

//go:linkname total go2rust/tests/XFAIL/linked_variables/counts.total
var total int

//go:linkname words go2rust/tests/XFAIL/linked_variables/counts.names
//go:linkname span go2rust/tests/XFAIL/linked_variables/counts.kept
var (
	words []string
	span  bounds
)

//go:linkname overflow runtime.overflowError
var overflow error

func try(name string, f func()) {
	defer func() {
		r := recover()
		err, ok := r.(runtime.Error)
		fmt.Println(name, r, ok, ok && err == overflow)
	}()
	f()
}

func main() {
	n := uint64(len(os.Args) - 1)
	try("overflow", func() { fmt.Println(bits.Div64(5, 1, 3+n)) })
	try("divide", func() { fmt.Println(bits.Div64(5, 1, n)) })
	try("divide a word", func() { fmt.Println(bits.Div(5, 1, uint(n))) })
	try("remainder", func() { fmt.Println(bits.Rem64(5, 1, n)) })
	try("divide 32 bits", func() { fmt.Println(bits.Div32(5, 1, uint32(n))) })
	try("overflow of 32 bits", func() { fmt.Println(bits.Div32(5, 1, uint32(3+n))) })
	divide := bits.Div64
	try("a function value", func() { fmt.Println(divide(5, 1, n)) })
	try("a nil map", func() { reflect.ValueOf(map[int]int(nil)).SetMapIndex(reflect.ValueOf(1), reflect.ValueOf(2)) })

	counts.Add(3)
	total += 4
	counts.Add(5)
	fmt.Println(total, counts.Total())
	fmt.Println(words, span)
	span.to = 20
	fmt.Println(counts.Kept())
}
