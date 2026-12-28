package main

import (
	"errors"
	"fmt"
	"io"
	"reflect"
)

type None func()

func (None) M() {}

type Result func() int

func (Result) M() {}

type Several func(int, string, []byte, map[string]error) (*int, error, float64)

func (Several) Alpha(int) string { return "alpha" }
func (Several) Beta()            {}
func (Several) hidden()          {}

type Variadic func(string, ...any) error

func (v Variadic) Call(format string) error { return v(format, 1, 2) }

type Node struct{ next Taking }

type Taking func(Node, *Node) []Node

func (Taking) M() {}

type Generic[T any] func(T, []T) T

func (g Generic[T]) Twice(x T) T { return g(g(x, nil), nil) }

type OnPointer func(bool) string

func (*OnPointer) M() {}

type Without func(uint8) uint16

type Request struct{ path string }

type Handler interface{ Serve(io.Writer, *Request) }

type HandlerFunc func(io.Writer, *Request)

func (f HandlerFunc) Serve(w io.Writer, r *Request) { f(w, r) }

type Embeds struct{ Several }

func show[T any]() {
	t := reflect.TypeFor[T]()
	fmt.Print(t, " variadic ", t.IsVariadic(), " in")
	for in := range t.Ins() {
		fmt.Print(" ", in)
	}
	fmt.Print(" out")
	for i := range t.NumOut() {
		fmt.Print(" ", t.Out(i))
	}
	fmt.Print(" methods")
	for i := range t.NumMethod() {
		m := t.Method(i)
		fmt.Print(" ", m.Name, " ", m.Type)
	}
	fmt.Println()
}

func convert[A, B any]() {
	a, b := reflect.TypeFor[A](), reflect.TypeFor[B]()
	fmt.Println(a, "and", b, "convertible", a.ConvertibleTo(b), b.ConvertibleTo(a), "assignable", a.AssignableTo(b), b.AssignableTo(a))
}

func main() {
	show[None]()
	show[Result]()
	show[Several]()
	show[Variadic]()
	show[Taking]()
	show[Generic[string]]()
	show[OnPointer]()
	show[Without]()
	show[HandlerFunc]()

	convert[None, func()]()
	convert[Result, func() int]()
	convert[Result, func() string]()
	convert[Result, None]()
	convert[Several, func(int, string, []byte, map[string]error) (*int, error, float64)]()
	convert[Several, func(int, string, []byte, map[string]error) (*int, error)]()
	convert[Variadic, func(string, ...any) error]()
	convert[Variadic, func(string, []any) error]()
	convert[Generic[int], func(int, []int) int]()
	convert[HandlerFunc, func(io.Writer, *Request)]()
	convert[HandlerFunc, Handler]()

	variadic := reflect.ValueOf(Variadic(func(format string, args ...any) error {
		return errors.New(fmt.Sprintf(format, len(args)) + " arguments")
	}))
	fmt.Println(variadic.Call([]reflect.Value{reflect.ValueOf("%d"), reflect.ValueOf(1), reflect.ValueOf("x")})[0])
	fmt.Println(variadic.MethodByName("Call").Call([]reflect.Value{reflect.ValueOf("%d")})[0])
	fmt.Println(variadic.Convert(reflect.TypeFor[func(string, ...any) error]()).Interface().(func(string, ...any) error)("%d", 1, 2, 3))

	made := reflect.MakeFunc(reflect.TypeFor[Several](), func(in []reflect.Value) []reflect.Value {
		n := int(in[0].Int()) + in[1].Len() + in[2].Len() + in[3].Len()
		return []reflect.Value{reflect.ValueOf(&n), reflect.ValueOf(&io.EOF).Elem(), reflect.ValueOf(1.5)}
	}).Interface().(Several)
	p, err, f := made(1, "ab", []byte("cde"), map[string]error{"f": nil})
	fmt.Println(*p, err, f, made.Alpha(0), reflect.TypeOf(made).Method(0).Func.Call([]reflect.Value{reflect.ValueOf(made), reflect.ValueOf(1)})[0])
	fmt.Println(reflect.ValueOf(Embeds{made}).MethodByName("Alpha").Call([]reflect.Value{reflect.ValueOf(2)})[0])
}
