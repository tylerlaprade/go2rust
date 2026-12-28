// Go writes a numbered function literal for a generic function used as a
// value where its type arguments depend on a type parameter, so the literals
// after it are numbered from there.
package main

import (
	"fmt"
	"path/filepath"
	"reflect"
	"runtime"

	"example/q"
)

func id[T any](v T) T { return v }

func none[T any]() string { return where(1) }

func many[T any](vs ...T) int { return len(vs) }

func two[A, B any](a A, b B) (B, A) { return b, a }

func apply[T any](f func(T) T, v T) T { return f(v) }

func where(skip int) string {
	pcs := make([]uintptr, 8)
	pcs = pcs[:runtime.Callers(skip+1, pcs)]
	frames := runtime.CallersFrames(pcs)
	out := ""
	for {
		f, more := frames.Next()
		out += f.Function + " "
		if !more || f.Function == "main.main" {
			return out
		}
	}
}

func show(what string, f any) {
	fn := runtime.FuncForPC(reflect.ValueOf(f).Pointer())
	file, line := fn.FileLine(fn.Entry())
	fmt.Println(what, fn.Name(), filepath.Base(file), line)
}

type box[T any] struct{ v T }

func (b box[T]) each() {
	show("in a method", id[T])
	show("in a method, of the type", id[box[T]])
	func() { fmt.Println("method literal", where(1)) }()
}

func use[T any](v T) {
	g := id[T]
	g(v)
	show("id[T]", g)
	show("id[[]T]", id[[]T])
	show("id[int]", id[int])
	apply(id, v)
	var h func(T) T = id
	show("inferred", h)
	id(v)
	id[T](v)
	(id[T])(v)
	show("parentheses", (id[T]))
	show("far", q.Far[T])
	show("far, two", q.Two[T, int])
	show("far, ints", q.Two[int, int])
	q.Far(v)
	func() { fmt.Println("literal", where(1)) }()
	w := none[T]
	fmt.Println("through the value", w())
	show("many", many[T])
	fmt.Println(many[T](v, v))
	m := many[T]
	fmt.Println(m(v, v, v))
	var pair func(T, string) (string, T) = two
	a, b := pair(v, "x")
	fmt.Println(a, b)
	type local struct{ v T }
	type plain struct{ n int }
	show("local", id[local])
	show("plain local", id[plain])
	func() {
		k := id[T]
		fmt.Println(k(v))
	}()
	defer id[T](v)
	defer func() { fmt.Println("deferred", where(1)) }()
	f := id[T]
	defer f(v)
	fs := []func(T) T{id, id[T], func(v T) T { return v }}
	for i, f := range fs {
		show(fmt.Sprint("list ", i), f)
	}
	func() { fmt.Println("last", where(1)) }()
	fmt.Println(reflect.ValueOf(id[T]).Pointer() == reflect.ValueOf(id[T]).Pointer())
}

type num int

func (n num) Get() int { return int(n) }

func nothing([]reflect.Value) []reflect.Value { return nil }

func stubs() {
	name := func(what string, v reflect.Value) {
		fn := runtime.FuncForPC(v.Pointer())
		file, line := fn.FileLine(fn.Entry())
		fmt.Println(what, fn.Name(), filepath.Base(file)[:4], line > 1)
	}
	made := reflect.MakeFunc(reflect.TypeOf(func() {}), nothing)
	name("made", made)
	name("made, a func", reflect.ValueOf(made.Interface().(func())))
	method := reflect.ValueOf(num(3)).Method(0)
	name("method", method)
	get := method.Interface().(func() int)
	name("method, a func", reflect.ValueOf(get))
	fmt.Println(get())
}

func same[T any]() func(T) T { return id[T] }

func main() {
	stubs()
	use(1)
	use("s")
	box[int]{1}.each()
	show("outside", id[string])
	var k func(int) int = id
	show("outside, inferred", k)
	show("outside, unnamed", id[struct{ a []int }])
	fmt.Println(reflect.ValueOf(same[int]()).Pointer() == reflect.ValueOf(same[int]()).Pointer())
	func() { fmt.Println("main", where(1)) }()
}
