// A named func type has its underlying type's signature to reflect:
// MakeFunc of it, Call, NumIn, In, NumOut, Out and IsVariadic work, and
// so does a func type whose signature mentions itself, as a lexer's
// state functions do. Named func types had no signature (Go's
// issue30041: MakeFunc of `type ft func() *int` panicked).
package main

import (
	"fmt"
	"reflect"
)

type ft func() *int

type binop func(a, b int) int

type lexer struct{ n int }

type stateFn func(*lexer) stateFn

func step(l *lexer) stateFn {
	l.n++
	if l.n < 3 {
		return step
	}
	return nil
}

func rf([]reflect.Value) []reflect.Value {
	return []reflect.Value{reflect.ValueOf((*int)(nil))}
}

func main() {
	var fn ft
	fn = reflect.MakeFunc(reflect.TypeOf(fn), rf).Interface().(ft)
	fmt.Println(fn() == nil)

	add := binop(func(a, b int) int { return a + b })
	t := reflect.TypeOf(add)
	fmt.Println(t, t.NumIn(), t.In(0), t.NumOut(), t.Out(0), t.IsVariadic())
	out := reflect.ValueOf(add).Call([]reflect.Value{reflect.ValueOf(2), reflect.ValueOf(3)})
	fmt.Println(out[0].Int())
	fmt.Println(t.ConvertibleTo(reflect.TypeOf(func(a, b int) int { return 0 })))

	st := reflect.TypeOf(stateFn(step))
	fmt.Println(st, st.In(0), st.Out(0) == st)
	l := &lexer{}
	for s := stateFn(step); s != nil; {
		r := reflect.ValueOf(s).Call([]reflect.Value{reflect.ValueOf(l)})
		s = r[0].Interface().(stateFn)
	}
	fmt.Println(l.n)
}
