// runtime.FuncForPC of a function literal's code gives the name gc gives it
// and where it begins. gc also writes a literal for a method value, a method
// expression or a generic function's value that depends on a type parameter,
// so the literals after one are numbered from there.
package main

import (
	"fmt"
	"path/filepath"
	"reflect"
	"runtime"

	dotted "example/a.b"
)

func name(what string, f any) { show(what, reflect.ValueOf(f).Pointer()) }

func show(what string, pc uintptr) {
	fn := runtime.FuncForPC(pc)
	if fn == nil {
		fmt.Println(what, "none")
		return
	}
	file, line := fn.FileLine(fn.Entry())
	fmt.Println(what, fn.Name(), filepath.Base(file), line)
}

func use(any) {}

type getter interface{ get() int }

type getterOf[T any] interface{ take(T) T }

type num int

func (n num) get() int { return int(n) }
func (n num) Get() int { return int(n) }

type pair[T any] struct{ a, b T }

func (p pair[T]) left() T    { return p.a }
func (p *pair[T]) set(v T)   { p.a = v }
func (p pair[T]) take(v T) T { return v }

func (p pair[T]) names() {
	use(p.left)
	name("method literal", func() T { return p.a })
	use(pair[T].left)
	name("method literal two", func() T { return p.b })
	defer p.left()
	name("method after calls", func() {})
}

func id[T any](v T) T { return v }

func apply[T any](f func(T) T, v T) T { return f(v) }

func numbered[T getter, U any](v T, u pair[U]) {
	name("before", func() {})
	use(v.get)
	use(T.get)
	name("between", func() {})
	use((&u).set)
	defer func() {
		use(u.left)
		name("in literal", func() {})
	}()
	_ = u.left()
	_ = pair[U].left(u)
	name("after a called expression", func() {})
	var g getterOf[U] = u
	use(g.take)
	name("after an interface's", func() {})
	type holds struct{ getter }
	use(holds.get)
	use(holds{v}.get)
	use(pair[int].left)
	use(pair[int]{}.left)
	name("after holds", func() {})
	apply(id, v)
	name("after an inferred function", func() {})
	id[T](v)
	(id[T])(v)
	use(id[int])
	name("after calls", func() {})
	use((id[[]T]))
	name("last", func() {})
}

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
	name("method, a func", reflect.ValueOf(method.Interface().(func() int)))
}

func main() {
	numbered(num(1), pair[string]{"a", "b"})
	pair[int]{}.names()
	for i := range 2 {
		name("in a loop", func() { fmt.Println(i) })
	}
	literals()
	stubs()
	for _, t := range []reflect.Type{reflect.TypeOf(num(1)), reflect.TypeOf(dotted.T{})} {
		for i := range t.NumMethod() {
			show(t.String()+" "+t.Method(i).Name, t.Method(i).Func.Pointer())
		}
	}
	name("dotted.Plain", dotted.Plain)
	name("dotted.Closure()", dotted.Closure())
	fmt.Println(dotted.Plain(), dotted.T{}.Get(), dotted.Closure()())
	fmt.Println(reflect.TypeOf(dotted.T{}).PkgPath())
}
