// runtime.FuncForPC of a method value's, a method expression's or a function
// literal's code gives the name of the function gc writes for it, and where
// it begins. Programs name their handlers so.
package main

import (
	"fmt"
	"path/filepath"
	"reflect"
	"runtime"
	"sort"
	"strings"
	"time"

	dotted "example/a.b"
	"example/q"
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

type getter interface{ get() int }

type getterOf[T any] interface{ take(T) T }

type num int

func (n num) get() int { return int(n) }

type pair[T any] struct{ a, b T }

func (p pair[T]) left() T    { return p.a }
func (p *pair[T]) set(v T)   { p.a = v }
func (p pair[T]) take(v T) T { return v }

func (p pair[T]) names() {
	name("method p.left", p.left)
	name("method literal", func() T { return p.a })
	name("method pair[T].left", pair[T].left)
	name("method literal two", func() T { return p.b })
	defer p.left()
	name("method after calls", func() {})
}

type wrap struct{ pair[int] }

type box struct{ q.Base }

type list []int

func (l list) Len() int { return len(l) }

func numbered[T getter, U any](v T, u pair[U]) {
	name("before", func() {})
	name("v.get", v.get)
	name("T.get", T.get)
	name("between", func() {})
	name("u.left", u.left)
	name("(&u).set", (&u).set)
	defer func() {
		name("in literal u.left", u.left)
		name("in literal", func() {})
		name("in literal v.get", v.get)
	}()
	_ = u.left()
	_ = pair[U].left(u)
	name("after a called expression", func() {})
	var g getterOf[U] = u
	name("g.take", g.take)
	name("getterOf[U].take", getterOf[U].take)
	type local struct{ num }
	name("local.get", local.get)
	name("local{}.get", local{}.get)
	type holds struct{ getter }
	name("holds.get", holds.get)
	name("holds{v}.get", holds{v}.get)
	name("pair[int].left", pair[int].left)
	name("pair[int]{}.left", pair[int]{}.left)
	name("last", func() {})
}

func chain() *pair[int] { return &pair[int]{} }

type T1 struct{ f func() }

func (t T1) run() { t.f() }

var global = num(3).get

func main() {
	numbered(num(1), pair[string]{"a", "b"})
	pair[int]{}.names()
	name("global", global)
	name("chain", chain().set)
	name("wrap.left", wrap.left)
	name("wrap{}.left", wrap{}.left)
	name("box.Shown", box.Shown)
	name("box{}.Shown", box{}.Shown)
	name("(*box).Change", (*box).Change)
	a, b := q.Names()
	name("Hidden.hidden", a)
	name("Base.hidden", b)
	name("b.hidden", q.Of(q.Base{}))
	name("struct{ q.Base }.Shown", struct{ q.Base }.Shown)
	name("struct{ *q.Base }.Change", struct{ *q.Base }.Change)
	name("struct{ sort.Interface }.Len", struct{ sort.Interface }.Len)
	name("struct tagged", struct {
		q.Base `json:"x"`
		n      []q.Base
	}.Shown)
	name("fmt.Stringer.String", fmt.Stringer.String)
	name("time.Second.String", time.Second.String)
	name("(*strings.Builder).WriteString", new(strings.Builder).WriteString)
	name("sort.Interface.Len", sort.Interface.Len)
	name("list.Len", list.Len)
	name("reflect.Type.Name", reflect.TypeOf(0).Name)
	t := T1{func() { fmt.Println("ran") }}
	name("t.f", t.f)
	func() {
		defer t.run()
		go func() {}()
	}()
	for i := range 2 {
		name("in a loop", func() { fmt.Println(i) })
	}
	fmt.Println(reflect.ValueOf(num(1).get).Pointer() == reflect.ValueOf(num(2).get).Pointer())
	name("both", func(f func(num) int) any { return f }(num.get))
	embedded()
	literals()
	for _, t := range []reflect.Type{reflect.TypeOf(box{}), reflect.TypeOf(new(box)), reflect.TypeOf(dotted.T{})} {
		for i := range t.NumMethod() {
			show(t.String()+" "+t.Method(i).Name, t.Method(i).Func.Pointer())
		}
	}
	name("dotted.Plain", dotted.Plain)
	name("dotted.T.Get", dotted.T.Get)
	name("dotted.T{}.Get", dotted.T{}.Get)
	name("dotted.Closure()", dotted.Closure())
	fmt.Println(dotted.Plain(), dotted.T{}.Get(), dotted.Closure()())
	fmt.Println(reflect.TypeOf(dotted.T{}).PkgPath())
}
