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

type getter interface{ Get() int }

func main() {
	t := &p.T{}
	mine := []uintptr{p.At(p.Plain), p.At(p.Gen[int]), p.At(p.T.Get), p.At((*p.T).Set), p.At(t.Get), p.At(t.Set)}
	for i, c := range p.Codes(t) {
		fmt.Println(i, c == mine[i])
	}
	fmt.Println("variable", p.At(p.F) == p.At(p.Plain))
	fmt.Println("literal", p.At(p.Literal()) == p.At(p.Literal()))
	b := reflect.ValueOf(bag{p.Plain}).Field(0)
	fmt.Println("field", b.Pointer() == p.At(p.Plain), uintptr(b.UnsafePointer()) == p.At(p.Plain))
	fmt.Println("printed", fmt.Sprintf("%p", p.Plain) == fmt.Sprintf("%#x", p.At(p.Plain)), fmt.Sprint(bag{p.Plain}) == fmt.Sprintf("{%#x}", p.At(p.Plain)))
	var g getter = t
	fmt.Println("interface", p.At(g.Get) == p.At(g.Get), p.At(g.Get) == p.At(t.Get), p.At(getter.Get) == p.At(getter.Get))
	m, _ := reflect.TypeOf(*t).MethodByName("Get")
	fmt.Println("reflect", m.Func.Pointer() == p.At(p.T.Get))
	fmt.Println("generic", p.At(p.Gen[int]) == p.At(p.Gen[string]))
	fmt.Println("different", p.At(t.Get) == p.At(t.Set), p.At(p.T.Get) == p.At(t.Get))
	h, k := t.Get, t.Get
	fmt.Println("two values", p.At(h) == p.At(k))
}
