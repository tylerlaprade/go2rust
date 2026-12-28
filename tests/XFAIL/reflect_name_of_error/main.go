package main

import (
	"fmt"
	"reflect"
)

type Failure error

type Holder struct {
	error
	Cause error
	Any   any
}

func fails(error) (int, error) { return 0, nil }

func show(t reflect.Type) { fmt.Printf("%q %q %q\n", t.Name(), t.PkgPath(), t.String()) }

func main() {
	failure := reflect.TypeFor[error]()
	show(failure)
	show(reflect.TypeFor[Failure]())
	show(reflect.TypeFor[any]())
	show(reflect.TypeFor[interface{ Error() string }]())
	show(reflect.TypeFor[*error]())
	show(reflect.TypeFor[[]error]())
	show(reflect.TypeOf(fails).In(0))
	show(reflect.TypeOf(fails).Out(1))
	holder := reflect.TypeFor[Holder]()
	for i := range holder.NumField() {
		f := holder.Field(i)
		fmt.Println(f.Name, f.PkgPath, f.Anonymous)
		show(f.Type)
	}
	show(reflect.MapOf(reflect.TypeFor[string](), failure).Elem())
	literal := reflect.TypeFor[interface{ Error() string }]()
	fmt.Println(failure == literal, failure.AssignableTo(literal), literal.AssignableTo(failure), failure.ConvertibleTo(literal))
	fmt.Println(reflect.TypeFor[[]error]().AssignableTo(reflect.TypeFor[[]interface{ Error() string }]()))
	fmt.Println(failure.NumMethod(), failure.Method(0).Name, failure.Method(0).Type)
}
