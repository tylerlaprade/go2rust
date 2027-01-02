// reflect.Value.Call calls a function value with arguments in Values, and
// reflect.MakeFunc makes a function of a given type from one that takes
// and returns Values, as net/http/httptrace composes hooks with them.
package main

import (
	"errors"
	"fmt"
	"reflect"
	"strings"
)

type greeter interface{ Greet() string }

type english struct{ name string }

func (e english) Greet() string { return "hello " + e.name }

func describe(g greeter, n int) (string, error) {
	if g == nil {
		return "", errors.New("no greeter")
	}
	return strings.Repeat(g.Greet()+";", n), nil
}

func main() {
	f := reflect.ValueOf(describe)
	out := f.Call([]reflect.Value{reflect.ValueOf(english{"ann"}), reflect.ValueOf(2)})
	fmt.Println(out[0].String(), out[1].IsNil(), out[1].Kind())

	var none greeter
	out = f.Call([]reflect.Value{reflect.Zero(reflect.TypeOf((*greeter)(nil)).Elem()), reflect.ValueOf(1)})
	fmt.Printf("%q %v %v\n", out[0].String(), out[1].Interface(), none == nil)

	// A swap of any two-argument, two-result function type.
	swap := func(in []reflect.Value) []reflect.Value {
		return []reflect.Value{in[1], in[0]}
	}
	var intSwap func(int, int) (int, int)
	fn := reflect.MakeFunc(reflect.TypeOf(intSwap), swap)
	reflect.ValueOf(&intSwap).Elem().Set(fn)
	fmt.Println(intSwap(1, 2))
	var strSwap func(string, string) (string, string)
	reflect.ValueOf(&strSwap).Elem().Set(reflect.MakeFunc(reflect.TypeOf(strSwap), swap))
	fmt.Println(strSwap("a", "b"))

	// A hook that calls two others, as httptrace's compose does.
	var calls []string
	first := func(s string) { calls = append(calls, "first "+s) }
	second := func(s string) { calls = append(calls, "second "+s) }
	both := reflect.MakeFunc(reflect.TypeOf(first), func(args []reflect.Value) []reflect.Value {
		reflect.ValueOf(first).Call(args)
		return reflect.ValueOf(second).Call(args)
	}).Interface().(func(string))
	both("x")
	fmt.Println(calls)

	// A made function's result of an interface type, nil and not.
	var pick func(bool) error
	reflect.ValueOf(&pick).Elem().Set(reflect.MakeFunc(reflect.TypeOf(pick), func(args []reflect.Value) []reflect.Value {
		if args[0].Bool() {
			return []reflect.Value{reflect.ValueOf(errors.New("picked"))}
		}
		return []reflect.Value{reflect.Zero(reflect.TypeOf((*error)(nil)).Elem())}
	}))
	fmt.Println(pick(true), pick(false) == nil)

	defer func() { fmt.Println("recovered:", recover()) }()
	f.Call([]reflect.Value{reflect.ValueOf(english{"bo"})})
}
