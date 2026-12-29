package main

import (
	"fmt"
	"reflect"
	"unsafe"
)

type number int

func (n number) Read() int      { return int(n) }
func (n number) Add(by int) int { return int(n) + by }
func (number) hidden() string   { return "hidden" }
func (number) Ω() string        { return "Ω" }
func (number) _under() string   { return "_under" }

type pair struct{ a, b string }

func (p pair) Read() int { return len(p.a + p.b) }

type reader interface{ Read() int }

type mixed interface {
	hidden() string
	Ω() string
	Read() int
}

func try(what string, f func()) {
	defer func() {
		if r := recover(); r != nil {
			fmt.Println(what, "panics:", r)
		}
	}()
	f()
}

func main() {
	var n number
	read := reflect.ValueOf(&n).Elem().Method(1).Interface().(func() int)
	copied := reflect.ValueOf(n).Method(1).Interface().(func() int)
	add := reflect.ValueOf(&n).Elem().MethodByName("Add").Interface().(func(int) int)
	fmt.Println(read(), copied(), add(10))
	n = 1
	fmt.Println(read(), copied(), add(10))

	p := &pair{"a", "b"}
	throughPointer := reflect.ValueOf(p).Method(0).Interface().(func() int)
	p.a = "longer"
	fmt.Println(throughPointer())

	var r reader = number(5)
	held := reflect.ValueOf(&r).Elem().Method(0).Interface().(func() int)
	fmt.Println(held())
	r = pair{"another", "type"}
	fmt.Println(held())
	r = nil
	try("a nil interface", func() { held() })

	for _, t := range []reflect.Type{reflect.TypeFor[number](), reflect.TypeFor[*number](), reflect.TypeFor[mixed](), reflect.TypeFor[interface {
		hidden() string
		Ω() string
	}]()} {
		fmt.Println(t, t.NumMethod())
		for i := range t.NumMethod() {
			m := t.Method(i)
			fmt.Println(" ", m.Name, m.PkgPath, m.Type)
		}
	}
	m, ok := reflect.TypeFor[number]().MethodByName("Ω")
	fmt.Println(m.Name, ok, reflect.ValueOf(n).MethodByName("Ω").Call(nil)[0])
	var x mixed = n
	fmt.Println(x.hidden(), x.Ω(), x.Read(), reflect.ValueOf(&x).Elem().MethodByName("Ω").Call(nil)[0])
	fmt.Println(reflect.TypeFor[number]().Implements(reflect.TypeFor[mixed]()))
	_, ok = any(p).(mixed)
	fmt.Println(ok)
	try("a missing method", func() { fmt.Println(any(p).(mixed)) })

	s := []int{7, 8, 9}[:1]
	reflect.ValueOf(&s).Elem().Grow(5)
	fmt.Println(len(s), s[:3], s[:6][3:])
	q := []*int{new(int), new(int)}[:0]
	reflect.ValueOf(&q).Elem().Grow(3)
	fmt.Println(*q[:2][1], q[:3][2] == nil)

	none := reflect.Zero(reflect.ArrayOf(0, reflect.TypeFor[[]int]())).Interface()
	try("a key of no slices", func() { map[any]int{}[none] = 1 })
	try("no slices", func() { fmt.Println(none == none) })
	inside := reflect.StructOf([]reflect.StructField{{Name: "A", Type: reflect.TypeFor[int]()}, {Name: "B", Type: reflect.TypeFor[[]int]()}})
	try("a struct with a slice", func() { map[any]int{}[reflect.Zero(inside).Interface()] = 1 })
	fine := reflect.Zero(reflect.ArrayOf(0, reflect.TypeFor[string]())).Interface()
	fmt.Println(map[any]int{fine: 2}[fine], unsafe.Sizeof(n))
}
