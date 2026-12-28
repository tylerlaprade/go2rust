package main

import (
	"fmt"
	"reflect"
)

type Handler func(name string, sizes ...int) (int, error)

func (h Handler) Serve(name string) int {
	n, _ := h(name, 1, 2)
	return n
}

func (h Handler) String() string { return "a handler" }

func (h Handler) hidden() {}

type Source func() []byte

func (Source) Close() error { return nil }

type Sink func(Source)

func (*Sink) Flush() {}

type Plain func(int8) string

func describe(t reflect.Type) {
	fmt.Println(t, t.NumIn(), t.NumOut(), t.IsVariadic(), t.NumMethod())
	for i := range t.NumIn() {
		fmt.Println("  in", t.In(i))
	}
	for i := range t.NumOut() {
		fmt.Println("  out", t.Out(i))
	}
	for i := range t.NumMethod() {
		m := t.Method(i)
		fmt.Println("  method", m.Name, m.Type)
	}
}

func main() {
	describe(reflect.TypeFor[Handler]())
	describe(reflect.TypeFor[Source]())
	describe(reflect.TypeFor[Sink]())
	describe(reflect.TypeFor[Plain]())
	fmt.Println(reflect.TypeFor[*Sink]().NumMethod())

	literal := func(name string, sizes ...int) (int, error) { return len(name) + len(sizes), nil }
	handler := reflect.TypeFor[Handler]()
	fmt.Println(reflect.TypeOf(literal).ConvertibleTo(handler), reflect.TypeOf(literal).AssignableTo(handler))
	fmt.Println(handler.ConvertibleTo(reflect.TypeFor[Source]()))
	converted := reflect.ValueOf(literal).Convert(handler)
	fmt.Println(converted.Method(0).Call([]reflect.Value{reflect.ValueOf("four")})[0])
	fmt.Println(converted.Call([]reflect.Value{reflect.ValueOf("abc"), reflect.ValueOf(7)})[0])
	fmt.Println(converted.Interface().(fmt.Stringer))
	fmt.Println(converted.Interface().(Handler).Serve("sixsix"))

	made := reflect.MakeFunc(reflect.TypeFor[Source](), func([]reflect.Value) []reflect.Value {
		return []reflect.Value{reflect.ValueOf([]byte("made"))}
	})
	fmt.Println(string(made.Interface().(Source)()), made.Interface().(Source).Close())
}
