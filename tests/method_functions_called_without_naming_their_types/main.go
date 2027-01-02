package main

import (
	"bytes"
	"fmt"
	"io"
	"reflect"
	"strings"
	"time"
)

type T struct{ n int }

func (t T) Get(a int, b string) string                   { return fmt.Sprint(t.n, a, b) }
func (t T) Many(xs ...int) (int, error)                  { return len(xs) + t.n, nil }
func (t *T) Set(n int)                                   { t.n = n }
func (t T) None()                                        { fmt.Println("none", t.n) }
func (t T) Self(o T) T                                   { return T{t.n + o.n} }
func (t T) Boom(m map[string]int)                        { m["x"] = 1 }
func (t T) Weird(f func(T) error, c chan<- *T) io.Reader { return strings.NewReader("weird") }

type Gen[A any] struct{ v A }

func (g Gen[A]) Val(p *A) A { return g.v }

type Emb struct {
	*T
	extra int
}

type Getter func(T, int, string) string
type Holder struct{ F func(T, T) T }
type Num int

func (n Num) Add(m Num) Num { return n + m }

func as[A, R any](m reflect.Method) func(A) R {
	f, _ := m.Func.Interface().(func(A) R)
	return f
}
func as2[A, B, R any](m reflect.Method) func(A, B) R { return m.Func.Interface().(func(A, B) R) }

type P struct{ s string }

func (p P) Str() string           { return "P" + p.s }
func (p P) Cat(q P) string        { return p.s + q.s }
func (p P) Two(q P) (string, int) { return p.s + q.s, 2 }

func try(name string, f func()) {
	defer func() {
		if r := recover(); r != nil {
			fmt.Println(name, "panics:", r)
		}
	}()
	f()
	fmt.Println(name, "done")
}

func method(v any, name string) reflect.Method {
	m, ok := reflect.TypeOf(v).MethodByName(name)
	if !ok {
		panic("no method " + name)
	}
	return m
}

func call(v any, name string, args ...any) []any {
	in := []reflect.Value{reflect.ValueOf(v)}
	for _, a := range args {
		in = append(in, reflect.ValueOf(a))
	}
	var out []any
	for _, r := range method(v, name).Func.Call(in) {
		out = append(out, r.Interface())
	}
	return out
}

func main() {
	t := T{5}
	try("call get", func() { fmt.Println(call(t, "Get", 1, "x")...) })
	try("call many", func() { fmt.Println(call(t, "Many", 1, 2, 3)...) })
	try("call slice", func() {
		fmt.Println(method(t, "Many").Func.CallSlice([]reflect.Value{reflect.ValueOf(t), reflect.ValueOf([]int{4, 5})})[0].Int())
	})
	try("call set", func() { call(&t, "Set", 9); fmt.Println(t.n) })
	try("call none", func() { call(t, "None") })
	try("call through pointer", func() { fmt.Println(call(&t, "Self", T{1})...) })
	try("call boom", func() { call(t, "Boom", map[string]int(nil)) })
	try("call generic", func() { p := 2.5; fmt.Println(call(Gen[float64]{1.5}, "Val", &p)...) })
	try("call promoted", func() { fmt.Println(call(Emb{&t, 1}, "Get", 7, "e")...) })
	try("call weird", func() {
		b, _ := io.ReadAll(call(t, "Weird", func(T) error { return nil }, make(chan<- *T))[0].(io.Reader))
		fmt.Println(string(b))
	})
	try("call num", func() { fmt.Println(call(Num(3), "Add", Num(4))...) })
	try("call library", func() { fmt.Println(call(time.Second, "Truncate", time.Minute)...) })
	try("call buffer", func() { fmt.Println(call(bytes.NewBufferString("abc"), "Len")...) })
	try("nil receiver", func() { fmt.Println(call((*T)(nil), "Get", 1, "x")...) })
	try("too few", func() { method(t, "Get").Func.Call(nil) })
	try("wrong receiver", func() {
		method(t, "Get").Func.Call([]reflect.Value{reflect.ValueOf(1), reflect.ValueOf(1), reflect.ValueOf("")})
	})
	try("types", func() {
		for _, v := range []any{t, &t, Emb{&t, 1}, Num(1), Gen[string]{"s"}} {
			for m := range reflect.TypeOf(v).Methods() {
				fmt.Printf("%s %v %T %v %v\n", m.Name, m.Type, m.Func.Interface(), m.Func.Kind(), m.Func.IsNil())
			}
		}
	})
	try("generic assertion", func() { fmt.Println(as[P, string](method(P{"a"}, "Str"))(P{"b"})) })
	try("generic assertion of two", func() { fmt.Println(as2[P, P, string](method(P{"a"}, "Cat"))(P{"b"}, P{"c"})) })
	try("generic miss", func() { fmt.Println(as[P, int](method(P{"a"}, "Str")) == nil) })
	try("into a variable", func() {
		var f func(P, P) (string, int)
		reflect.ValueOf(&f).Elem().Set(method(P{"a"}, "Two").Func)
		fmt.Println(f(P{"q"}, P{"r"}))
	})
	try("into a field", func() {
		var h Holder
		reflect.ValueOf(&h).Elem().Field(0).Set(method(t, "Self").Func)
		fmt.Println(h.F(T{1}, T{2}))
	})
	try("convert to a named type", func() {
		g := method(t, "Get").Func.Convert(reflect.TypeFor[Getter]()).Interface().(Getter)
		fmt.Println(g(T{8}, 1, "n"))
	})
	try("into any", func() {
		var a any
		reflect.ValueOf(&a).Elem().Set(method(t, "None").Func)
		if f, ok := a.(func(T)); ok {
			f(T{77})
		}
	})
	try("map of functions", func() {
		m := map[string]reflect.Value{}
		for x := range reflect.TypeOf(P{}).Methods() {
			m[x.Name] = x.Func
		}
		fmt.Println(len(m), m["Str"].Call([]reflect.Value{reflect.ValueOf(P{"m"})})[0])
	})
	try("same pointer", func() {
		a, b := method(t, "Get").Func.Pointer(), method(t, "Get").Func.Pointer()
		fmt.Println(a == b, a != 0, a != method(t, "None").Func.Pointer())
	})
	try("interface method", func() {
		m := reflect.TypeFor[io.Reader]().Method(0)
		fmt.Println(m.Func.IsValid(), m.Type)
	})
	anon := struct{ P }{P{"anon"}}
	try("anonymous struct", func() { fmt.Println(call(anon, "Str")...) })
	try("anonymous struct asserted", func() { fmt.Println(method(anon, "Str").Func.Interface().(func(struct{ P }) string)(anon)) })
	type local struct{ P }
	try("local type", func() { fmt.Println(call(local{P{"loc"}}, "Str")...) })
	try("made", func() {
		f := reflect.MakeFunc(method(P{}, "Str").Type, func(a []reflect.Value) []reflect.Value { return []reflect.Value{reflect.ValueOf("made")} })
		fmt.Println(f.Call([]reflect.Value{reflect.ValueOf(P{})})[0])
	})
}
