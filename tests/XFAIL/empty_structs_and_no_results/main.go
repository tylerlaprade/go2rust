package main

import (
	"fmt"
	"reflect"
	"test/empties"
	"unsafe"
)

type T struct{}

func (T) M() struct{} { return struct{}{} }

type U struct{}

func (U) M() {}

type named struct{}

type tail struct {
	n     int32
	empty struct{}
}

func run[V any](f func() V) V { return f() }

func pair() (struct{}, error) { return struct{}{}, nil }

func nothing() {}

func one() struct{} { return struct{}{} }

func deferred() (out struct{}) {
	defer func() { fmt.Println("  deferred", out, recover()) }()
	panic("stop")
}

func hides(Empty int) (int, struct{}) {
	const Func = 2
	seen := map[int]struct{}{Empty: {}}
	return Empty*Func + len(seen), seen[Empty]
}

func declares() string {
	type Empty struct{ n int }
	x, y := Empty{3}, struct{}{}
	return fmt.Sprintf("%T %v %T", x, x, y)
}

func generic[Empty comparable](x Empty) map[Empty]struct{} {
	return map[Empty]struct{}{x: {}}
}

func call(f any) (out []reflect.Value) {
	defer func() {
		if r := recover(); r != nil {
			fmt.Println("  panicked", r)
		}
	}()
	return reflect.ValueOf(f).Call(nil)
}

func main() {
	var f any = func() struct{} { return struct{}{} }
	_, noResult := f.(func())
	_, result := f.(func() struct{})
	_, namedResult := f.(func() named)
	_, noMethodResult := any(T{}).(interface{ M() })
	_, methodResult := any(T{}).(interface{ M() struct{} })
	_, other := any(U{}).(interface{ M() struct{} })
	fmt.Printf("%T %v %v %v %v %v %v\n", f, noResult, result, namedResult, noMethodResult, methodResult, other)

	switch f.(type) {
	case func():
		fmt.Println("nothing")
	case func() named:
		fmt.Println("named")
	case func() struct{}:
		fmt.Println("struct{}")
	}

	for _, f := range []any{nothing, one, pair, func(struct{}) {}, func() named { return named{} }, T.M, U.M, T{}.M, func() (a, b struct{}) { return }} {
		t := reflect.TypeOf(f)
		fmt.Println(t, t.NumIn(), t.NumOut())
		if t.NumIn() == 0 {
			for _, v := range call(f) {
				fmt.Println(" ", v.Type(), v.Kind(), v.Interface())
			}
		}
	}
	fmt.Println(reflect.TypeOf(nothing) == reflect.TypeOf(one), reflect.TypeOf(one) == reflect.TypeOf(f), reflect.TypeFor[struct{}](), reflect.TypeFor[struct{}]() == reflect.TypeFor[named]())
	made := reflect.MakeFunc(reflect.TypeOf(one), func([]reflect.Value) []reflect.Value {
		fmt.Println("  made")
		return []reflect.Value{reflect.ValueOf(struct{}{})}
	}).Interface().(func() struct{})
	fmt.Println(made())
	quiet := reflect.MakeFunc(reflect.TypeOf(nothing), func([]reflect.Value) []reflect.Value {
		fmt.Println("  quiet")
		return nil
	}).Interface().(func())
	quiet()
	fmt.Println(reflect.ValueOf(T{}).Method(0).Type(), reflect.ValueOf(U{}).Method(0).Type(), reflect.TypeFor[T]().Method(0).Type)

	fmt.Println(run(one), run(func() struct{} { return struct{}{} }), run(func() int { return 4 }))
	a, err := pair()
	fmt.Println(a, err, deferred())

	seen := map[string]struct{}{"a": {}}
	seen["b"] = struct{}{}
	_, has := seen["c"]
	done := make(chan struct{}, 1)
	go func() { done <- struct{}{} }()
	v, ok := <-done
	close(done)
	w, open := <-done
	fmt.Printf("%d %v %v %v %v %v %T %+v %#v\n", len(seen), has, v, ok, w, open, done, seen, struct{}{})
	array, list := [3]struct{}{}, make([]struct{}, 2, 5)
	list = append(list, struct{}{}, array[1])
	pointer := &list[0]
	*pointer = struct{}{}
	fmt.Println(len(array), len(list), cap(list) >= 4, list, struct{}{} == array[0], any(struct{}{}) == any(array[2]), any(struct{}{}) == any(named{}))
	fmt.Println(unsafe.Sizeof(array), unsafe.Sizeof(struct{}{}), unsafe.Sizeof(tail{}), unsafe.Offsetof(tail{}.empty), named(struct{}{}), struct{}(named{}))
	keys := map[struct{}]int{{}: 1}
	keys[struct{}{}]++
	anyKeys := map[any]int{struct{}{}: 5}
	fmt.Println(keys, anyKeys[struct{}{}], anyKeys[named{}])
	if x := (struct{}{}); x == (struct{}{}) {
		fmt.Println("equal")
	}

	fmt.Println(hides(5))
	fmt.Println(declares())
	fmt.Println(generic("k"), generic(1.5))
	set := empties.Set{}
	fmt.Println(set.Add("x"), set, empties.Empty{Name: "mine"})
	fmt.Printf("%T %T\n", empties.Set.Add, empties.Empty{})
	var Empty = struct{}{}
	fmt.Println(Empty, tail{n: 1, empty: Empty})
}
