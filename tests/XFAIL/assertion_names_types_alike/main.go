// A failed type assertion between two types that print alike says why
// they differ: they come from different scopes or different packages
// (Go's test/fixedbugs/issue26094.go). unsafe.Pointer is the type
// Pointer of the package unsafe (test/fixedbugs/issue44830.go).
package main

import (
	"fmt"
	randv1 "math/rand"
	randv2 "math/rand/v2"
	"reflect"
	"unsafe"
)

var X any

type T struct{}

func F1() {
	type T struct{}
	X = T{}
}

func check(f func()) {
	defer func() { fmt.Println(recover()) }()
	f()
}

func main() {
	F1()
	check(func() { _ = X.(T) })
	X = T{}
	check(func() {
		type T struct{}
		_ = X.(T)
	})
	X = randv1.New(randv1.NewSource(1))
	check(func() { _ = X.(*randv2.Rand) })
	check(func() { _ = X.(*T) })

	t := reflect.TypeOf(unsafe.Pointer(nil))
	fmt.Printf("%q %q %q %v\n", t.PkgPath(), t.Name(), t.String(), t.Kind())
}
