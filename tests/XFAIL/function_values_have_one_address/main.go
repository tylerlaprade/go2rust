// A function has one address, which reflect's Value.Pointer and %p give,
// wherever in the program its value was made. Programs compare handlers by
// it, and keep them in maps by it.
package main

import (
	"fmt"
	"reflect"

	"example/p"
)

type bag struct{ F func() }

func main() {
	mine := []uintptr{p.At(p.Plain), p.At(p.Gen[int])}
	for i, c := range p.Codes() {
		fmt.Println(i, c == mine[i])
	}
	fmt.Println("variable", p.At(p.F) == p.At(p.Plain))
	fmt.Println("literal", p.At(p.Literal()) == p.At(p.Literal()))
	b := reflect.ValueOf(bag{p.Plain}).Field(0)
	fmt.Println("field", b.Pointer() == p.At(p.Plain), uintptr(b.UnsafePointer()) == p.At(p.Plain))
	fmt.Println("printed", fmt.Sprintf("%p", p.Plain) == fmt.Sprintf("%#x", p.At(p.Plain)), fmt.Sprint(bag{p.Plain}) == fmt.Sprintf("{%#x}", p.At(p.Plain)))
	fmt.Println("generic", p.At(p.Gen[int]) == p.At(p.Gen[string]))
	names := map[uintptr]string{p.At(p.Plain): "plain", p.At(p.Gen[int]): "generic"}
	fmt.Println("found", names[p.Codes()[0]], names[p.Codes()[1]])
}
