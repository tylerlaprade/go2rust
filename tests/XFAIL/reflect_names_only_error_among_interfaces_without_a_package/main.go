package main

import (
	"fmt"
	"reflect"
	"unsafe"
)

type Named interface{ Error() string }
type byteLike = byte

func show[T any](what string) {
	t := reflect.TypeFor[T]()
	fmt.Printf("%s: name %q path %q string %q kind %v methods %d comparable %v\n", what, t.Name(), t.PkgPath(), t.String(), t.Kind(), t.NumMethod(), t.Comparable())
}

func main() {
	show[error]("error")
	show[any]("any")
	show[interface{ Error() string }]("literal")
	show[Named]("Named")
	show[*error]("*error")
	show[[]error]("[]error")
	show[map[string]error]("map")
	show[byteLike]("byte")
	show[rune]("rune")
	show[unsafe.Pointer]("unsafe.Pointer")
	show[fmt.Stringer]("fmt.Stringer")
	show[func(error) error]("func")
	show[struct{ error }]("embedded")
	e, l := reflect.TypeFor[error](), reflect.TypeFor[interface{ Error() string }]()
	fmt.Println(e == l, e.AssignableTo(l), l.AssignableTo(e), e.ConvertibleTo(l))
	fmt.Println(reflect.TypeFor[[]error]().Elem() == e, reflect.SliceOf(e) == reflect.TypeFor[[]error]())
	f := reflect.TypeFor[struct{ error }]().Field(0)
	fmt.Println(f.Name, f.PkgPath, f.Anonymous, f.Type.Name())
	fn := reflect.TypeFor[func(error) error]()
	fmt.Println(fn.In(0).Name(), fn.Out(0).Name())
}
