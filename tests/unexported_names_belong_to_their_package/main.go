package main

import (
	"errors"
	"fmt"
	"go/ast"
	"reflect"
	"testing"
)

type hid struct{ v int }

func (hid) get() int  { return 1 }
func (*hid) set(int)  {}
func (hid) Seen() int { return 2 }

type getter interface{ get() int }
type both interface {
	get() int
	Seen() int
}
type mixed interface {
	ast.Expr
	get() int
}
type wrapped struct{ ast.Expr }
type embeds struct{ hid }

func impl[I any](name string, t reflect.Type) {
	fmt.Print(" ", name, " ", t.Implements(reflect.TypeFor[I]()))
}

type hiddenErr struct{}

func (hiddenErr) Error() string { return "hidden" }
func (hiddenErr) code() int     { return 7 }

type Plain struct{ V int }

func (p Plain) Get() int { return p.V }

type GetsPtr struct{ V int }

func (p *GetsPtr) Get() int { return p.V + 100 }
func (p GetsPtr) Val() int  { return p.V + 200 }

type Getter interface{ Get() int }

type Quiet struct{ V int }

func (q Quiet) get() int { return q.V }

func try(name string, f func()) {
	fmt.Print(name, ":")
	defer func() {
		if r := recover(); r != nil {
			fmt.Print(" panic: ", r)
		}
		fmt.Println()
	}()
	f()
}

func methods(t reflect.Type) {
	for i := range t.NumMethod() {
		m := t.Method(i)
		fmt.Printf(" %s/%q/%v/%v", m.Name, m.PkgPath, m.Type, m.IsExported())
	}
}

func structOf(v any, more ...reflect.StructField) reflect.Value {
	t := reflect.TypeOf(v)
	name := t.Name()
	if t.Kind() == reflect.Pointer {
		name = t.Elem().Name()
	}
	f := reflect.StructField{Name: name, Type: t, Anonymous: true}
	r := reflect.New(reflect.StructOf(append([]reflect.StructField{f}, more...))).Elem()
	r.Field(0).Set(reflect.ValueOf(v))
	return r
}

type otherErr struct{}

func (*otherErr) Error() string { return "other" }

func fromTo[I, T any](x I) T { return any(x).(T) }

func assertTo[T any](x any) T { return x.(T) }

func main() {
	for _, t := range []reflect.Type{reflect.TypeFor[hid](), reflect.TypeFor[*hid](), reflect.TypeFor[embeds](), reflect.TypeFor[struct{ hid }](), reflect.TypeFor[*struct{ hid }](), reflect.TypeFor[getter](), reflect.TypeFor[both](), reflect.TypeFor[mixed](), reflect.TypeFor[wrapped](), reflect.TypeFor[*ast.Ident](), reflect.TypeFor[testing.TB]()} {
		fmt.Print(t, ":")
		impl[interface{ get() int }]("literal", t)
		impl[getter]("getter", t)
		impl[both]("both", t)
		impl[mixed]("mixed", t)
		impl[interface{ set(int) }]("set", t)
		impl[ast.Expr]("Expr", t)
		impl[interface{ exprNode() }]("exprNode", t)
		impl[testing.TB]("TB", t)
		fmt.Println()
	}
	for _, t := range []reflect.Type{reflect.TypeFor[getter](), reflect.TypeFor[interface{ get() int }](), reflect.TypeFor[both](), reflect.TypeFor[mixed](), reflect.TypeFor[ast.Expr](), reflect.TypeFor[hid](), reflect.TypeFor[*hid]()} {
		fmt.Printf("%v %q:", t, t.PkgPath())
		methods(t)
		fmt.Println()
	}
	st := reflect.TypeFor[struct {
		a int
		B string
	}]()
	fmt.Printf("%v %q %q %q\n", st, st.PkgPath(), st.Field(0).PkgPath, st.Field(1).PkgPath)
	var coder interface {
		error
		code() int
	}
	fmt.Println(errors.As(fmt.Errorf("x: %w", hiddenErr{}), &coder), coder != nil && coder.code() == 7)

	try("value", func() {
		v := structOf(Plain{5})
		g, ok := v.Interface().(Getter)
		fmt.Print(" ", ok, v.NumMethod(), v.Type().Implements(reflect.TypeFor[Getter]()))
		fmt.Print(" ", g.Get(), v.Method(0).Call(nil)[0], v.Interface().(interface{ Get() int }).Get())
	})
	try("value and a field", func() {
		v := structOf(Plain{6}, reflect.StructField{Name: "X", Type: reflect.TypeFor[string]()})
		g, ok := v.Interface().(Getter)
		fmt.Print(" ", ok, v.NumMethod(), v.Type())
		fmt.Print(" ", g.Get(), v.Method(0).Call(nil)[0])
	})
	try("pointer", func() {
		v := structOf(&GetsPtr{7})
		g, ok := v.Interface().(Getter)
		fmt.Print(" ", ok, v.NumMethod())
		fmt.Print(" ", g.Get(), v.Method(0).Call(nil)[0])
		w, ok := v.Interface().(interface{ Val() int })
		fmt.Print(" ", ok)
		fmt.Print(" ", w.Val())
	})
	try("value whose pointer has it", func() {
		v := structOf(GetsPtr{8})
		_, ok := v.Interface().(Getter)
		_, ok2 := v.Addr().Interface().(Getter)
		w := v.Interface().(interface{ Val() int })
		fmt.Print(" ", ok, ok2, v.NumMethod(), v.Addr().NumMethod(), " ", w.Val())
	})
	try("unexported", func() {
		v := structOf(Quiet{9})
		_, ok := v.Interface().(getter)
		fmt.Print(" ", ok, v.NumMethod(), v.Type().Implements(reflect.TypeFor[getter]()))
	})
	try("interface", func() {
		t := reflect.StructOf([]reflect.StructField{{Name: "Getter", Type: reflect.TypeFor[Getter](), Anonymous: true}})
		v := reflect.New(t).Elem()
		v.Field(0).Set(reflect.ValueOf(Plain{3}))
		g, ok := v.Interface().(Getter)
		fmt.Print(" ", ok, v.NumMethod())
		fmt.Print(" ", g.Get())
	})
	try("interface called by reflect", func() {
		t := reflect.StructOf([]reflect.StructField{{Name: "Getter", Type: reflect.TypeFor[Getter](), Anonymous: true}})
		fmt.Print(" ", reflect.New(t).Elem().Method(0).Call(nil)[0])
	})
	try("stringer", func() {
		t := reflect.StructOf([]reflect.StructField{{Name: "Kind", Type: reflect.TypeFor[reflect.Kind](), Anonymous: true}})
		v := reflect.New(t).Elem()
		v.Field(0).Set(reflect.ValueOf(reflect.Int))
		fmt.Print(" ", v.Interface())
		s := v.Interface().(fmt.Stringer)
		fmt.Print(" ", s.String(), s == v.Interface().(fmt.Stringer))
	})
	try("missing", func() { _ = structOf(Plain{5}).Interface().(fmt.Stringer) })

	try("assert Stringer", func() { assertTo[fmt.Stringer](1) })
	try("assert error nil", func() { assertTo[error](nil) })
	try("assert any nil", func() { assertTo[any](nil) })
	try("assert int nil", func() { assertTo[int](nil) })
	try("assert int", func() { assertTo[int]("s") })
	try("assert getter", func() { assertTo[getter](Plain{}) })
	try("assert literal", func() { assertTo[interface{ get() int }](Plain{}) })
	try("assert from error", func() { _ = error(hiddenErr{}).(fmt.Stringer) })
	try("assert from error to a type", func() { _ = error(hiddenErr{}).(*otherErr) })
	try("assert from nil error to a type", func() { var err error; _ = err.(*otherErr) })
	try("assert from a type parameter", func() { fromTo[error, *otherErr](hiddenErr{}) })
	try("assert from a type parameter to Stringer", func() { fromTo[error, fmt.Stringer](hiddenErr{}) })
	try("assert from a literal", func() { var x interface{ get() int } = hid{}; _ = x.(embeds) })
	try("plain Stringer", func() { var x any = 1; _ = x.(fmt.Stringer) })
	try("plain error nil", func() { var x any; _ = x.(error) })
	try("ok", func() { fmt.Print(" ", assertTo[error](hiddenErr{}), assertTo[any](3)) })
}
