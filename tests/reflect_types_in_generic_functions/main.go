package main

import (
	"fmt"
	"reflect"
)

type box[T any] struct{ v T }

func (b box[T]) Put(T, [9]uint16) T { return b.v }
func (b *box[T]) Inside() any       { return func(T, [8]uint16) {} }

func wrap[T any](x T) any   { return func(T) T { return x } }
func nested[T any](x T) any { return wrap([]T{x}) }
func again[T any](n int, x T) any {
	if n > 0 {
		return again(n-1, x)
	}
	return map[string]*[]T{}
}
func lazily[T any]() any { return wrap[map[string]T] }

type list[K comparable, V any] struct {
	items map[K][]V
	next  *list[K, V]
}

func (l list[K, V]) Each(func(K, V) bool) {}

func calls[A, R any](f any, a A) R { return f.(func(A) R)(a) }

func apply[F any](f F) any { return f }

func fn(in, out []reflect.Type) reflect.Type { return reflect.FuncOf(in, out, false) }
func ts(t ...reflect.Type) []reflect.Type    { return t }
func arr(n int) reflect.Type                 { return reflect.ArrayOf(n, reflect.TypeOf(uint16(0))) }

func main() {
	n, s := reflect.TypeOf(0), reflect.TypeOf("")
	i8 := reflect.TypeOf(int8(0))
	a := fn(ts(n), ts(n))
	b := fn(ts(reflect.SliceOf(s)), ts(reflect.SliceOf(s)))
	c := reflect.MapOf(s, reflect.PointerTo(reflect.SliceOf(i8)))
	d := fn(ts(reflect.MapOf(s, i8)), ts(reflect.TypeOf((*any)(nil)).Elem()))
	e := fn(ts(reflect.SliceOf(i8), arr(8)), nil)
	f := fn(ts(i8, s), ts(reflect.TypeOf(true)))
	g := reflect.MapOf(i8, reflect.SliceOf(s))
	fmt.Println(a == reflect.TypeOf(wrap(1)), b == reflect.TypeOf(nested("a")), c == reflect.TypeOf(again(3, int8(1))), d == reflect.TypeOf(lazily[int8]()))
	fmt.Println(e == reflect.TypeOf((&box[[]int8]{}).Inside()))
	l := reflect.TypeOf(list[int8, string]{})
	fmt.Println(f == l.Method(0).Type.In(1), g == l.Field(0).Type, fn(ts(l.Method(0).Type.In(1)), nil) == reflect.ValueOf(list[int8, string]{}).Method(0).Type())
	twice := reflect.MakeFunc(fn(ts(i8), ts(n)), func(in []reflect.Value) []reflect.Value {
		return []reflect.Value{reflect.ValueOf(int(2 * in[0].Int()))}
	}).Interface()
	fmt.Println(calls[int8, int](twice, 21))
	picked := fn(ts(n), ts(i8))
	fmt.Println(picked == reflect.TypeOf(apply(func(int) int8 { return 1 })), picked)
}
