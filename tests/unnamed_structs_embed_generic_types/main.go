package main

import (
	"fmt"
	"reflect"
)

type Result[T any] struct {
	Value T
	Name  string
}

func (r Result[T]) Get() (T, string) { return r.Value, r.Name }

func (r *Result[T]) Set(v T) { r.Value = v }

func (r Result[T]) Pair() struct{ Left, Right T } {
	return struct{ Left, Right T }{r.Value, r.Value}
}

type Getter[T any] interface{ Get() (T, string) }

type Setter[T any] interface{ Set(T) }

type Number interface{ ~int | ~float64 }

type Sum[N Number] struct{ Total N }

func (s *Sum[N]) Add(n N) N {
	s.Total += n
	return s.Total
}

type Keyed[K comparable, V any] struct{ Entries map[K]V }

func (k Keyed[K, V]) At(key K) V { return k.Entries[key] }

func collect[T any](values []T) []Result[T] {
	results := make([]Result[T], len(values))
	ch := make(chan struct {
		int
		Result[T]
	}, len(values))
	for i := range values {
		go func(index int) {
			ch <- struct {
				int
				Result[T]
			}{index, Result[T]{Value: values[index], Name: fmt.Sprint("r", index)}}
		}(i)
	}
	for range values {
		res := <-ch
		results[res.int] = res.Result
	}
	return results
}

func box[T any](v T) any {
	return struct {
		int
		Result[T]
	}{1, Result[T]{Value: v}}
}

func pointerBox[T any](v T) any {
	return struct{ *Result[T] }{&Result[T]{Value: v, Name: "pointer"}}
}

func interfaceBox[T any](v T) any {
	return struct {
		Getter[T]
		Extra T
	}{Result[T]{Value: v, Name: "interface"}, v}
}

func two[N Number, K comparable](n N, k K) any {
	return &struct {
		Sum[N]
		Keyed[K, N]
	}{Sum[N]{n}, Keyed[K, N]{map[K]N{k: n}}}
}

func main() {
	fmt.Println(collect([]string{"a", "b", "c"}))
	fmt.Println(collect([]float64{1.5, 2.5}))

	b := box(7)
	_, same := b.(struct {
		int
		Result[int]
	})
	_, other := b.(struct {
		int
		Result[string]
	})
	fmt.Println(same, other)
	fmt.Printf("%T %+v\n", b, b)
	fmt.Println(b == box(7), b == box(8), b == box("7"))
	v, name := b.(Getter[int]).Get()
	fmt.Println(v, name == "")
	_, sets := b.(Setter[int])
	fmt.Println(sets)
	fmt.Println(b.(interface {
		Pair() struct{ Left, Right int }
	}).Pair())

	p := pointerBox("x")
	p.(Setter[string]).Set("y")
	fmt.Println(p.(Getter[string]).Get())
	fmt.Println(interfaceBox(2.5).(Getter[float64]).Get())

	t := two(1.5, "k")
	fmt.Println(t.(interface{ Add(float64) float64 }).Add(2), t.(interface{ At(string) float64 }).At("k"))
	for i := range reflect.TypeOf(t).NumMethod() {
		m := reflect.TypeOf(t).Method(i)
		fmt.Println(m.Name, m.Type)
	}

	func() {
		defer func() { fmt.Println("recovered:", recover()) }()
		fmt.Println(box([]int{1}) == box([]int{1}))
	}()
	var zero struct {
		int
		Result[[2]string]
	}
	fmt.Printf("%q\n", zero.Result.Value)
}
