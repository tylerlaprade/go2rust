package main

import "fmt"

// A value of an interface that is assignable to two other interfaces with
// the same methods, neither embedding the other, calls its methods on any
// receiver: a variable, a parameter, a field, an element, a call's result,
// an assertion's result and a method value. Values of two such interfaces
// compare by their dynamic values.

type T struct{ n int }

func (t *T) Name() string { return fmt.Sprint("T:", t.n) }
func (t *T) Bump()        { t.n++ }

type Named interface{ Name() string }
type Other interface{ Name() string }
type Both interface {
	Name() string
	Bump()
}

type box struct{ b Both }

var global Both = &T{100}

func get() Both { return &T{7} }

func use(p Both) string { return p.Name() }

func main() {
	var v Both = &T{5}
	var n Named = v
	var o Other = v
	v.Bump()
	fmt.Println(v.Name(), use(v), n.Name(), o.Name())
	bx := box{b: v}
	pb := &bx
	fmt.Println(bx.b.Name(), pb.b.Name())
	s := []Both{v}
	m := map[string]Both{"k": v}
	fmt.Println(s[0].Name(), m["k"].Name(), get().Name(), global.Name())
	var a any = v
	fmt.Println(a.(Both).Name())
	f := v.Name
	fmt.Println(f())

	var direct Named = &T{1}
	var other Other = direct
	fmt.Println(direct == other, other == direct, Named(&T{1}) == other)
}
