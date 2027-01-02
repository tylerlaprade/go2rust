package main

import (
	"errors"
	"fmt"
	"reflect"
	"sort"
	"strings"
)

type point struct{ X, Y int }

func (p point) Add(q point) point { return point{p.X + q.X, p.Y + q.Y} }
func (p point) Join(sep string, more ...any) string {
	return fmt.Sprint(p.X, sep, p.Y, len(more), more)
}
func (p point) Split() (x, y int, err error) {
	if p.X < 0 {
		return 0, 0, errors.New("negative")
	}
	return p.X, p.Y, nil
}
func (p *point) Move(dx int)              { p.X += dx }
func (p *point) Recovers()                { fmt.Println("recovered", recover(), p.X) }
func (p point) Panics(s string)           { panic(s + fmt.Sprint(p)) }
func (p point) Map(f func(int) int) point { return point{f(p.X), f(p.Y)} }
func (p point) Any(v any) (any, bool)     { _, ok := v.(point); return v, ok }

type named struct {
	point
	*strings.Builder
	Name string
}

type pair[K comparable, V any] struct {
	Key K
	Val V
}

func (p pair[K, V]) Swap(v V) (V, pair[K, V]) { return p.Val, pair[K, V]{p.Key, v} }
func (p *pair[K, V]) Set(k K, v V)            { p.Key, p.Val = k, v }

type number float64

func (n number) Twice() number { return n * 2 }

type words []string

func (w words) Len() int           { return len(w) }
func (w words) Less(i, j int) bool { return w[i] < w[j] }
func (w words) Swap(i, j int)      { w[i], w[j] = w[j], w[i] }

type adder func(point, point) point

type holder struct {
	Add   func(point, point) point
	Named adder
	Move  func(*point, int)
	Any   any
}

func method(v any, name string) reflect.Value {
	m, ok := reflect.TypeOf(v).MethodByName(name)
	if !ok {
		panic("no method " + name)
	}
	return m.Func
}

func caught(what string, f func()) {
	defer func() {
		if r := recover(); r != nil {
			fmt.Println(what, "panics:", r)
		}
	}()
	f()
}

func main() {
	p := point{1, 2}
	add := method(p, "Add").Interface().(func(point, point) point)
	fmt.Println(add(p, point{10, 20}), add(add(p, p), p))

	var h holder
	hv := reflect.ValueOf(&h).Elem()
	hv.Field(0).Set(method(p, "Add"))
	hv.Field(1).Set(method(p, "Add").Convert(reflect.TypeOf(adder(nil))))
	hv.Field(2).Set(method(&p, "Move"))
	hv.Field(3).Set(method(p, "Split"))
	h.Move(&p, 5)
	fmt.Println(h.Add(p, p), h.Named(p, p), p)
	x, y, err := h.Any.(func(point) (int, int, error))(p)
	fmt.Println(x, y, err)
	x, y, err = h.Any.(func(point) (int, int, error))(point{-1, 0})
	fmt.Println(x, y, err)

	join := method(p, "Join").Interface().(func(point, string, ...any) string)
	fmt.Println(join(p, "-"), join(p, "+", 1, "two", nil))
	fmt.Println(method(p, "Join").Type(), method(p, "Join").Type().IsVariadic())
	fmt.Println(method(p, "Map").Interface().(func(point, func(int) int) point)(p, func(n int) int { return n * n }))
	fmt.Println(method(p, "Any").Interface().(func(point, any) (any, bool))(p, p))
	fmt.Println(method(p, "Any").Interface().(func(point, any) (any, bool))(p, nil))

	n := named{point: point{3, 4}, Builder: &strings.Builder{}, Name: "n"}
	fmt.Println(method(n, "Add").Interface().(func(named, point) point)(n, p))
	method(n, "WriteString").Call([]reflect.Value{reflect.ValueOf(n), reflect.ValueOf("written")})
	fmt.Println(n.String(), method(n, "String").Interface().(func(named) string)(n))
	fmt.Println(method(n, "Len").Type(), method(n, "Grow").Type())

	q := pair[string, int]{"k", 1}
	old, next := method(q, "Swap").Interface().(func(pair[string, int], int) (int, pair[string, int]))(q, 9)
	fmt.Println(old, next)
	method(&q, "Set").Interface().(func(*pair[string, int], string, int))(&q, "z", 26)
	fmt.Println(q, method(number(2), "Twice").Interface().(func(number) number)(21))

	w := words{"c", "a", "b"}
	less := method(w, "Less").Interface().(func(words, int, int) bool)
	sort.Slice(w, func(i, j int) bool { return less(w, i, j) })
	fmt.Println(w)

	func() {
		defer method(&p, "Recovers").Interface().(func(*point))(&p)
		panic("for the method")
	}()
	func() {
		defer func() { fmt.Println("outer", recover()) }()
		defer h.Any.(func(point) (int, int, error))(p)
		method(p, "Panics").Interface().(func(point, string))(p, "boom")
	}()
	caught("nil receiver", func() { method(&p, "Add").Interface().(func(*point, point) point)(nil, p) })
	caught("nil receiver called", func() {
		method(&p, "Add").Call([]reflect.Value{reflect.ValueOf((*point)(nil)), reflect.ValueOf(p)})
	})
	caught("another type", func() { _ = method(p, "Add").Interface().(func(point) point) })

	made := reflect.MakeFunc(method(p, "Add").Type(), func(in []reflect.Value) []reflect.Value {
		return []reflect.Value{in[1]}
	}).Interface().(func(point, point) point)
	fmt.Println(made(p, point{7, 8}))

	for _, v := range []any{p, &p, q, &q, number(1), w} {
		t := reflect.TypeOf(v)
		for i := range t.NumMethod() {
			m := t.Method(i)
			fmt.Printf("%s %s %T %v\n", t, m.Name, m.Func.Interface(), m.Func.Kind())
		}
	}
}
