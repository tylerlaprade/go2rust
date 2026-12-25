package main

import (
	"fmt"
	"sync/atomic"
	"unique"
)

type mine struct{ v int }
type named interface{ Name() string }

type box[T any] struct{ v T }

func (b *box[T]) Load() T                                                  { return b.v }
func (b *box[T]) Store(v T)                                                { b.v = v }
func (b *box[T]) All() []T                                                 { return []T{b.v} }
func (b *box[T]) Map(f func(T) T) T                                        { return f(b.v) }
func (b *box[T]) Keep(p *T, m map[string]T, c chan<- T, a [3]T) (T, error) { return b.v, nil }
func (b *box[T]) Many(vs ...T) int                                         { return len(vs) }
func (b *box[T]) Self() *box[T]                                            { return b }
func (b *box[T]) Nest() pair[string, []T]                                  { return pair[string, []T]{} }
func (b *box[T]) Any(i interface{ Load() T }) T                            { return i.Load() }
func (b *box[T]) Str(s struct {
	A T `json:"a"`
}) T {
	return s.A
}

type pair[K comparable, V any] struct {
	k K
	v V
}

func (p pair[K, V]) Key() K                { return p.k }
func (p pair[K, V]) Value() V              { return p.v }
func (p pair[K, V]) Both() (K, V)          { return p.k, p.v }
func (p pair[K, V]) Swap() pair[string, K] { return pair[string, K]{"s", p.k} }
func (p pair[K, V]) String() V             { return p.v }

type holds struct{ box[string] }
type holdsOf[T any] struct {
	*box[T]
	n int
}
type failing[T any] struct{ v T }

func (f failing[T]) Error() T { return f.v }

type loader[T any] interface{ Load() T }
type ptrLoader[T any] interface{ Load() *T }
type mapper[T any] interface{ Map(func(T) T) T }
type loadString interface{ Load() string }
type loadInt interface{ Load() int }

func is[I any](v any) bool { _, ok := v.(I); return ok }

func sw(v any) string {
	switch x := v.(type) {
	case loadInt:
		return fmt.Sprint("int ", x.Load())
	case loadString:
		return fmt.Sprint("string ", x.Load())
	case loader[mine]:
		return fmt.Sprint("mine ", x.Load())
	case ptrLoader[int]:
		return fmt.Sprint("*int ", x.Load() != nil)
	case ptrLoader[mine]:
		return fmt.Sprint("*mine ", x.Load() != nil)
	case interface{ Load() []int }:
		return fmt.Sprint("[]int ", x.Load())
	case nil:
		return "nil"
	}
	return "none"
}

func swOf[T any](v any) string {
	switch v.(type) {
	case loader[[]T]:
		return "slice"
	case loader[T]:
		return "itself"
	case mapper[T]:
		return "mapper"
	}
	return "none"
}

func localA() any { type T struct{ a int }; return &box[T]{} }
func localB(v any) bool {
	type T struct{ a int }
	_, ok := v.(interface{ Load() T })
	return ok
}

func try(name string, f func()) {
	defer func() { fmt.Println(name, recover()) }()
	f()
}

func main() {
	vals := []any{&box[int]{1}, &box[string]{"s"}, &box[mine]{mine{2}}, &box[*int]{}, &box[*mine]{}, &box[[]int]{[]int{3}}, &holds{box[string]{"h"}}, holdsOf[int]{&box[int]{4}, 0}, &holdsOf[string]{&box[string]{"x"}, 1}, new(atomic.Pointer[mine]), new(atomic.Pointer[int]), new(atomic.Int64), nil, 5, box[int]{}}
	for i, v := range vals {
		fmt.Println(i, sw(v), swOf[int](v), swOf[string](v), is[loadInt](v), is[loadString](v), is[loader[int]](v), is[ptrLoader[int]](v), is[ptrLoader[mine]](v), is[mapper[int]](v), is[mapper[string]](v))
	}
	b := any(&box[int]{7})
	fmt.Println(is[interface{ All() []int }](b), is[interface{ All() []string }](b), is[interface{ All() []uint }](b))
	fmt.Println(is[interface{ Store(int) }](b), is[interface{ Store(string) }](b), is[interface{ Store(int) int }](b))
	fmt.Println(is[interface{ Map(func(int) int) int }](b), is[interface{ Map(func(int) string) int }](b), is[interface{ Map(func(int, int) int) int }](b))
	fmt.Println(is[interface {
		Keep(*int, map[string]int, chan<- int, [3]int) (int, error)
	}](b), is[interface {
		Keep(*int, map[string]int, chan int, [3]int) (int, error)
	}](b), is[interface {
		Keep(*int, map[string]int, chan<- int, [4]int) (int, error)
	}](b), is[interface {
		Keep(*int, map[int]int, chan<- int, [3]int) (int, error)
	}](b))
	fmt.Println(is[interface{ Many(...int) int }](b), is[interface{ Many([]int) int }](b), is[interface{ Many(...string) int }](b))
	fmt.Println(is[interface{ Self() *box[int] }](b), is[interface{ Self() *box[string] }](b), is[interface{ Self() any }](b))
	fmt.Println(is[interface{ Nest() pair[string, []int] }](b), is[interface{ Nest() pair[string, []string] }](b), is[interface{ Nest() pair[string, int] }](b))
	fmt.Println(is[interface {
		Any(interface{ Load() int }) int
	}](b), is[interface{ Any(loadInt) int }](b), is[interface {
		Any(interface{ Load() string }) int
	}](b), is[interface{ Any(any) int }](b))
	fmt.Println(is[interface {
		Str(struct {
			A int `json:"a"`
		}) int
	}](b), is[interface{ Str(struct{ A int }) int }](b), is[interface {
		Str(struct {
			B int `json:"a"`
		}) int
	}](b))
	p := any(pair[string, int]{"k", 9})
	fmt.Println(is[interface {
		Key() string
		Value() int
	}](p), is[interface {
		Key() int
		Value() string
	}](p), is[interface {
		Key() string
		Value() string
	}](p), is[interface{ Both() (string, int) }](p), is[interface{ Both() (int, string) }](p), is[interface{ Swap() pair[string, string] }](p), is[interface{ Swap() pair[string, int] }](p))
	fmt.Println(is[fmt.Stringer](p), is[fmt.Stringer](pair[int, string]{1, "text"}), p, pair[int, string]{1, "text"})
	fmt.Println(is[error](failing[int]{3}), is[error](failing[string]{"bad"}), failing[int]{3}, failing[string]{"bad"})
	fmt.Println(localB(localA()))
	fmt.Println(is[loader[byte]](any(&box[uint8]{})), is[loader[rune]](any(&box[int32]{})), is[loader[any]](any(&box[interface{}]{})), is[loader[error]](any(&box[error]{})), is[loader[named]](any(&box[error]{})), is[loader[interface{ Error() string }]](any(&box[error]{})))
	h := any(unique.Make("u"))
	fmt.Println(is[interface{ Value() string }](h), is[interface{ Value() int }](h), is[interface{ CompareAndSwap(*int, *int) bool }](any(new(atomic.Pointer[mine]))), is[interface{ CompareAndSwap(*mine, *mine) bool }](any(new(atomic.Pointer[mine]))))
	try("load", func() { fmt.Println(b.(loadString).Load()) })
	try("load int", func() { fmt.Println(b.(loadInt).Load()) })
	try("generic", func() { fmt.Println(b.(loader[string]).Load()) })
	try("pointer", func() { fmt.Println(any(new(atomic.Pointer[mine])).(ptrLoader[int]).Load()) })
	try("value receiver", func() { fmt.Println(any(box[int]{}).(loadInt).Load()) })
	try("two", func() {
		_ = p.(interface {
			Value() string
			Key() string
		})
	})
	var l loadInt = &box[int]{11}
	_, ok := l.(interface{ Self() *box[int] })
	_, bad := l.(interface{ Self() *box[string] })
	fmt.Println(ok, bad)
	try("from interface", func() { fmt.Println(l.(interface{ Self() *box[string] })) })
	sameNames()
	manyParameters()
}
