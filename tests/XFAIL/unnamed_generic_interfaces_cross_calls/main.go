package main

import "fmt"

type num int

func (n num) Get() int         { return int(n) }
func (n num) Set(v int) string { return fmt.Sprint("set ", int(n), " to ", v) }

type word string

func (w word) Get() string { return string(w) }

// An unnamed interface whose methods mention a type parameter is, for
// each type argument, the interface type spelled with it: values pass
// between the generic function and its callers as one type.
func pick[T any](x any) interface{ Get() T } {
	return x.(interface{ Get() T })
}

func get[T any](g interface{ Get() T }) T {
	return g.Get()
}

func all[T any](gs []interface{ Get() T }) []T {
	var out []T
	for _, g := range gs {
		out = append(out, g.Get())
	}
	return out
}

func both[T any](x interface {
	Get() T
	Set(T) string
}, v T) (T, string) {
	return x.Get(), x.Set(v)
}

func main() {
	var g interface{ Get() int } = pick[int](num(3))
	fmt.Println(g.Get(), get(g), get[string](word("hi")))

	gs := []interface{ Get() int }{num(1), num(2)}
	fmt.Println(all(gs))

	fmt.Println(both[int](num(5), 7))
	fmt.Printf("%T\n", pick[int])

	_, ok := any(word("x")).(interface{ Get() int })
	fmt.Println(ok)
	defer func() { fmt.Println("recovered:", recover() != nil) }()
	pick[int](word("y"))
}
