package main

import (
	"fmt"
	"reflect"
)

type point struct{ X, Y int8 }

func (p point) Never(q point, n int8) (point, bool) { return q, n > 0 }
func (p *point) Called(n int16, names ...string)    { p.X += int8(n) + int8(len(names)) }

type shape interface {
	Area(scale int32) (float32, point)
}

type hidden interface {
	area(scale int32, by [3]uint16) bool
}

type both interface {
	hidden
	Other([4]uint16)
}

type box[T any] struct{ v T }

func (b box[T]) Put(v T, n uint16) box[T] { return box[T]{v} }

type wrapper struct{ point }

type hook func(point) uint8

func (h hook) Run(p point, again hook) uint8 { return h(p) + again(p) }

func t[T any]() reflect.Type { return reflect.TypeFor[T]() }

func made(variadic bool, in []reflect.Type, out ...reflect.Type) reflect.Type {
	return reflect.FuncOf(in, out, variadic)
}

func plain(a uint32, b []point) map[point]uint32 { return map[point]uint32{b[0]: a} }

func generic[T any](v T) any { return func(a, b T) (T, uint64) { return v, 1 } }

func assert[A, R any](f any) func(A) R { return f.(func(A) R) }

func main() {
	never := made(false, []reflect.Type{t[point](), t[int8]()}, t[point](), t[bool]())
	called := made(true, []reflect.Type{t[int16](), t[[]string]()})
	area := made(false, []reflect.Type{t[int32]()}, t[float32](), t[point]())
	unseen := made(false, []reflect.Type{t[int32](), t[[3]uint16]()}, t[bool]())
	other := made(false, []reflect.Type{t[[4]uint16]()})
	put := made(false, []reflect.Type{t[int64](), t[uint16]()}, t[box[int64]]())
	run := made(false, []reflect.Type{t[point](), t[hook]()}, t[uint8]())
	whole := made(false, []reflect.Type{t[uint32](), t[[]point]()}, t[map[point]uint32]())

	p := &point{1, 2}
	p.Called(3, "a")
	fmt.Println(never == reflect.ValueOf(p).MethodByName("Never").Type(), never)
	fmt.Println(called == reflect.ValueOf(p).MethodByName("Called").Type(), called)
	m, _ := t[shape]().MethodByName("Area")
	fmt.Println(area == m.Type, area)
	fmt.Println(unseen == t[hidden]().Method(0).Type, unseen == t[both]().Method(1).Type, unseen)
	fmt.Println(other == t[both]().Method(0).Type, other)
	fmt.Println(put == reflect.ValueOf(box[int64]{}).Method(0).Type(), put)
	fmt.Println(never == reflect.ValueOf(wrapper{}).MethodByName("Never").Type())
	fmt.Println(run == reflect.ValueOf(hook(nil)).Method(0).Type(), run)
	fmt.Println(plain(4, []point{*p}), whole == reflect.TypeOf(plain), whole)
	fs := []func(point) int8{func(p point) int8 { return p.Y }}
	fmt.Println(fs[0](*p), t[[]func(point) int8]() == reflect.SliceOf(made(false, []reflect.Type{t[point]()}, t[int8]())))

	swap := reflect.MakeFunc(made(false, []reflect.Type{t[*point]()}, t[[2]int8]()), func(in []reflect.Value) []reflect.Value {
		at := in[0].Interface().(*point)
		return []reflect.Value{reflect.ValueOf([2]int8{at.Y, at.X})}
	}).Interface()
	fmt.Println(assert[*point, [2]int8](swap)(p))

	f := reflect.MakeFunc(whole, func(in []reflect.Value) []reflect.Value {
		return []reflect.Value{reflect.ValueOf(map[point]uint32{{9, 9}: uint32(in[0].Uint())})}
	})
	call := f.Interface().(func(uint32, []point) map[point]uint32)
	fmt.Println(call(7, nil))
	fmt.Printf("%T\n", generic("x"))
	fmt.Println(func(a int8, b uint64) string { return fmt.Sprint(a, b) }(1, 2))
}
