// Generic types of another package of the program, instantiated with the
// importer's types and with predeclared ones: each is written once per
// instantiation, as the importer's own generic types are.
package main

import (
	"fmt"

	"example.com/generictypes/kit"
)

type Item struct {
	Name  string
	Price int
}

func (i *Item) Key() string { return i.Name }

func main() {
	var s kit.Stack[int]
	s.Push(1)
	s.Push(2)
	v, ok := s.Pop()
	fmt.Println(v, ok, s.Len())

	var items kit.Stack[*Item]
	items.Push(&Item{"pen", 2})
	it, _ := items.Pop()
	_, empty := items.Pop()
	fmt.Println(it.Name, empty)

	seen := kit.Set[string]{}
	seen.Add("x")
	seen.Add("x")
	fmt.Println(seen.Has("x"), seen.Has("y"), len(seen))

	p := kit.MakePair("k", 3.5)
	q := kit.Pair[int, []string]{First: 1, Second: []string{"a"}}
	fmt.Println(p, p.First, q.Second, q)

	ix := kit.NewIndex[*Item]()
	ix.Put(&Item{"cup", 3})
	ix.Put(&Item{"ink", 1})
	ix.Put(&Item{"cup", 4})
	cup, found := ix.Get("cup")
	_, missing := ix.Get("pad")
	fmt.Println(cup.Price, found, missing, ix.Keys())

	var boxed any = p
	if back, ok := boxed.(kit.Pair[string, float64]); ok {
		fmt.Printf("%T %T %T %v\n", back, &s, ix, back.Second)
	}
}
