package main

import (
	"fmt"
	"strings"
)

// An interface type written as a literal, rather than declared, works
// wherever a declared interface does: as the type of a variable, a
// parameter, a result, a field, an element and a channel's values, and in
// conversions and assertions. Literals with the same methods are one type,
// and convert to and from a declared interface with those methods.

type S string
type I int

func (s S) Name() string { return "S:" + string(s) }
func (i I) Name() string { return fmt.Sprint("I:", int(i)) }

type Named interface{ Name() string }

type T struct{ n int }

func (t *T) Name() string { return fmt.Sprint("T:", t.n) }
func (t *T) Bump()        { t.n++ }

type holder struct {
	item interface{ Name() string }
}

func describe(x interface{ Name() string }) string { return "<" + x.Name() + ">" }

func pick(first bool) interface{ Name() string } {
	if first {
		return S("first")
	}
	return I(2)
}

func main() {
	c := make(chan interface{ Name() string }, 3)
	c <- I(0)
	c <- S("hi")
	c <- &T{1}
	for i := 0; i < 3; i++ {
		fmt.Println((<-c).Name())
	}

	var v interface {
		Name() string
		Bump()
	} = &T{5}
	v.Bump()
	fmt.Println(v.Name(), describe(v))

	var n Named = v
	var back interface{ Name() string } = n
	again := back
	fmt.Println(n.Name(), back.Name(), back == again)

	var none interface{ Name() string }
	fmt.Println(none == nil, describe(pick(true)), pick(false).Name())

	h := holder{item: S("field")}
	items := []interface{ Name() string }{I(7), S("x")}
	byKey := map[string]interface{ Name() string }{"k": I(9)}
	var parts []string
	for _, it := range items {
		parts = append(parts, it.Name())
	}
	fmt.Println(h.item.Name(), strings.Join(parts, ","), byKey["k"].Name())

	var anything any = &T{3}
	if b, ok := anything.(interface{ Bump() }); ok {
		b.Bump()
	}
	if nm, ok := anything.(interface{ Name() string }); ok {
		fmt.Println(nm.Name())
	}
	_, ok := any(S("s")).(interface{ Bump() })
	fmt.Println(ok)
}
