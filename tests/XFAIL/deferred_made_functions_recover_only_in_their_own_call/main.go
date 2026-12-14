package main

import (
	"fmt"
	"reflect"
)

// A function reflect.MakeFunc made, deferred, runs its Go function as
// the deferred call: recover there stops the panic, and recover in
// another made function that one calls does not.
func outer(args []reflect.Value) []reflect.Value {
	args[0].Interface().(func())()
	return nil
}

func inner(args []reflect.Value) []reflect.Value {
	fmt.Println("inner recovered:", recover())
	return nil
}

func direct(args []reflect.Value) []reflect.Value {
	fmt.Println("direct recovered:", recover())
	return nil
}

func run(f func()) {
	defer func() { fmt.Println("caller recovered:", recover()) }()
	defer f()
	panic("boom")
}

func runWith(f func(func()), g func()) {
	defer func() { fmt.Println("caller recovered:", recover()) }()
	defer f(g)
	panic("bang")
}

func main() {
	f2 := reflect.MakeFunc(reflect.TypeOf((func(func()))(nil)), outer).Interface().(func(func()))
	f3 := reflect.MakeFunc(reflect.TypeOf((func())(nil)), inner).Interface().(func())
	runWith(f2, f3)
	d := reflect.MakeFunc(reflect.TypeOf((func())(nil)), direct).Interface().(func())
	run(d)
}
