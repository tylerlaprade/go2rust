package main

import (
	"fmt"
	"reflect"

	"example/lib"
)

type localI interface{ m() string }

type localT struct{ s string }

func (t localT) m() string { return "main.m " + t.s }

type both struct {
	localT
	lib.T
}

type wants interface {
	m() string
	lib.I
}

func call(w wants) string { return w.m() + ", " + lib.Call(w) }

func literal(w interface {
	lib.I
	m() string
}) string {
	f := w.m
	return f() + ", " + lib.Call(w)
}

type outer struct {
	wants
	n int
}

type byValue struct {
	lib.T
	s string
}

func (h byValue) m() string { return "main.byValue " + h.s }

type byPointer struct {
	lib.T
	s string
}

func (h *byPointer) m() string { h.s += "!"; return "main.byPointer " + h.s }

type generic[V any] struct {
	lib.T
	v V
}

func (g generic[V]) m() string { return fmt.Sprint("main.generic ", g.v) }

type deeper struct {
	*byPointer
	n int
}

func hiding() {
	v, p, g := byValue{lib.T{N: 5}, "v"}, &byPointer{lib.T{N: 6}, "p"}, generic[int]{lib.T{N: 7}, 8}
	fmt.Println(v.m(), v.T, lib.Call(v), lib.Call(&v), call(v), call(&v))
	fmt.Println(p.m(), p.T, lib.Call(p), lib.Call(*p), call(p))
	fmt.Println(g.m(), g.T, lib.Call(g), call(g), call(&g))
	d := deeper{p, 9}
	fmt.Println(d.m(), lib.Call(d), call(d), call(&d))
	unnamed := struct {
		byValue
		n int
	}{v, 10}
	fmt.Println(unnamed.m(), lib.Call(unnamed), call(unnamed))
	for _, x := range []any{v, &v, *p, p, g, d, unnamed} {
		_, isLocal := x.(localI)
		_, isWants := x.(wants)
		fmt.Println(isLocal, isWants, lib.Is(x), reflect.TypeOf(x).NumMethod())
	}
}

func main() {
	hiding()
	b := both{localT{"x"}, lib.T{N: 4}}
	var i localI = b
	var j lib.I = &b
	fmt.Println(i.m(), lib.Call(j), b.m())
	fmt.Println(call(b), call(&b), literal(b))
	var e any = b
	_, isLocal := e.(localI)
	_, isWants := e.(wants)
	fmt.Println(isLocal, isWants, lib.Is(e))
	e = lib.T{}
	_, isLocal = e.(localI)
	_, isWants = e.(wants)
	fmt.Println(isLocal, isWants, lib.Is(e))
	e = localT{}
	_, isLocal = e.(localI)
	_, isWants = e.(wants)
	fmt.Println(isLocal, isWants, lib.Is(e))
	o := outer{b, 1}
	fmt.Println(o.m(), lib.Call(o), call(o))
	fmt.Println(reflect.TypeOf(b).NumMethod(), reflect.TypeFor[wants]().NumMethod(), reflect.TypeFor[wants](), reflect.TypeOf(literal))
	t := reflect.TypeFor[wants]()
	for k := range t.NumMethod() {
		m := t.Method(k)
		fmt.Println(m.Name, m.PkgPath, m.Type)
	}
	fmt.Println(reflect.TypeOf(b).Implements(t), reflect.TypeOf(localT{}).Implements(t), reflect.TypeFor[lib.T]().Implements(reflect.TypeFor[lib.I]()), reflect.TypeFor[lib.T]().Implements(reflect.TypeFor[localI]()))
	defer func() { fmt.Println(recover()) }()
	_ = e.(wants)
}
