package main

import (
	"example/p"
	"fmt"
	"io"
	"reflect"
	"strings"
)

type reader strings.Reader
type inner p.Inner
type holds struct{ p.Inner }
type blank struct {
	_ int
	A int
}

type A interface{ Alpha() string }
type Z interface{ Zeta() string }
type AZ interface {
	Alpha() string
	Zeta() string
}
type Az struct{}

func (Az) Alpha() string { return "alpha" }
func (Az) Zeta() string  { return "zeta" }

type Num int

func (n Num) Add(m int, more ...int) (int, error) {
	for _, x := range more {
		m += x
	}
	return int(n) + m, io.EOF
}
func (n *Num) Inc() { *n++ }

type Fn func() int

func (f Fn) Call() int { return f() }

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

func fields(t reflect.Type) {
	fmt.Print(t, " ", t.PkgPath(), ":")
	for i := range t.NumField() {
		f := t.Field(i)
		fmt.Printf(" %s/%s/%v", f.Name, f.PkgPath, f.IsExported())
	}
	fmt.Println()
}

func embed(ts ...any) reflect.Value {
	var fs []reflect.StructField
	for _, x := range ts {
		t, ok := x.(reflect.Type)
		if !ok {
			t = reflect.TypeOf(x)
		}
		name := t.Name()
		if t.Kind() == reflect.Pointer {
			name = t.Elem().Name()
		}
		fs = append(fs, reflect.StructField{Name: name, Type: t, Anonymous: true})
	}
	v := reflect.New(reflect.StructOf(fs)).Elem()
	for i, x := range ts {
		if _, ok := x.(reflect.Type); !ok {
			v.Field(i).Set(reflect.ValueOf(x))
		}
	}
	return v
}

func has[T any](v reflect.Value) {
	_, ok := v.Interface().(T)
	fmt.Print(" ", ok, "/", v.Type().Implements(reflect.TypeFor[T]()))
}

func main() {
	fields(reflect.TypeFor[strings.Reader]())
	fields(reflect.TypeFor[reader]())
	fields(reflect.TypeFor[p.Inner]())
	fields(reflect.TypeFor[inner]())
	fields(reflect.TypeFor[holds]())
	fields(reflect.TypeFor[blank]())
	fields(reflect.TypeOf(p.Local()))
	fields(reflect.TypeFor[struct {
		p.Inner
		b int
	}]())
	fmt.Println(reflect.TypeFor[inner]().ConvertibleTo(reflect.TypeFor[p.Inner]()), reflect.TypeFor[struct{ a int }]() == reflect.TypeOf(p.Local()), reflect.TypeFor[struct{ a int }]().ConvertibleTo(reflect.TypeOf(p.Local())))
	try("same text", func() { _ = p.Local().(struct{ a int }) })
	sec := reflect.TypeFor[p.Secret]()
	for _, x := range []any{p.Inner{}, holds{}, &holds{}, inner{}, struct{ p.Inner }{}} {
		fmt.Print(" ", reflect.TypeOf(x).Implements(sec), p.Is(x))
	}
	fmt.Println()

	try("sorted", func() {
		v := embed(reflect.TypeFor[A](), reflect.TypeFor[Z]())
		has[A](v)
		has[Z](v)
		has[AZ](v)
		fmt.Print(" ", v.NumMethod())
	})
	try("unsorted", func() {
		v := embed(reflect.TypeFor[Z](), reflect.TypeFor[A]())
		has[A](v)
		has[Z](v)
		has[AZ](v)
		_ = v.Interface().(AZ)
	})
	try("twice", func() {
		v := embed(Az{}, reflect.TypeFor[A]())
		has[AZ](v)
		fmt.Print(" ", v.NumMethod(), v.Interface().(AZ).Alpha(), v.Interface().(AZ).Zeta())
	})
	try("arguments", func() {
		n := Num(3)
		v := embed(n)
		x := v.Interface().(interface {
			Add(int, ...int) (int, error)
		})
		fmt.Print(" ", fmt.Sprint(x.Add(1, 2, 3)), v.Method(0).Call([]reflect.Value{reflect.ValueOf(1)})[0])
		f := v.Method(0).Interface().(func(int, ...int) (int, error))
		fmt.Print(" ", fmt.Sprint(f(10, 20)))
		has[interface{ Inc() }](v)
	})
	try("pointer method value", func() {
		n := Num(3)
		v := embed(&n)
		v.Interface().(interface{ Inc() }).Inc()
		f := v.MethodByName("Inc").Interface().(func())
		f()
		fmt.Print(" ", n, v.NumMethod())
		g := v.Method(2).Interface().(func(int, ...int) (int, error))
		fmt.Print(" ", fmt.Sprint(g(100)))
	})
	try("function", func() {
		v := embed(Fn(func() int { return 42 }))
		fmt.Print(" ", v.Interface().(interface{ Call() int }).Call(), v.Method(0).Call(nil)[0], v.Method(0).Interface().(func() int)())
	})
	try("stub's value", func() {
		v := embed(reflect.TypeFor[A]())
		f := v.Method(0).Interface().(func() string)
		fmt.Print(" made")
		f()
	})
	try("pointer to made", func() {
		v := embed(Az{})
		has[AZ](v.Addr())
		fmt.Print(" ", v.Addr().NumMethod())
	})
	try("nested", func() {
		in := embed(Az{})
		t := reflect.StructOf([]reflect.StructField{{Name: "In", Type: in.Type(), Anonymous: true}})
		v := reflect.New(t).Elem()
		has[AZ](v)
		fmt.Print(" ", v.NumMethod(), v.Interface().(AZ).Zeta())
	})
	try("two interfaces alike", func() {
		a, b := embed(Num(1)).Interface(), embed(Num(1)).Interface()
		type adder interface {
			Add(int, ...int) (int, error)
		}
		fmt.Print(" ", a == b, a.(adder) == b.(adder), a.(adder) == embed(Num(2)).Interface().(adder))
		m := map[adder]int{a.(adder): 1}
		m[b.(adder)]++
		fmt.Print(" ", len(m))
	})
	try("embedded from another package", func() { embed(p.Inner{}); fmt.Print(" fine") })
	try("promoted from another package", func() { embed(reflect.TypeFor[Promoted]()) })
	try("switch", func() {
		switch x := embed(Az{}).Interface().(type) {
		case fmt.Stringer:
			fmt.Print(" stringer")
		case AZ:
			fmt.Print(" ", x.Alpha())
		}
	})
}

type Promoted struct{ p.Inner }
