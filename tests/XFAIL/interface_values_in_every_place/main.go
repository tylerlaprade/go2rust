package main

import (
	"errors"
	"fmt"
	"strings"
)

type level int

func (l level) String() string { return fmt.Sprintf("level %d", int(l)) }

type name string

func (n name) Error() string { return "bad " + string(n) }

type maker interface {
	of(n int) string
}

type repeater struct{ word string }

func (r repeater) of(n int) string { return strings.Repeat(r.word, n) }

type holder[T any] interface {
	get() T
}

type cell[T any] struct{ v T }

func (c *cell[T]) get() T { return c.v }

func hold[T any](v T) holder[T] { return &cell[T]{v} }

func describe(v any) string {
	switch v := v.(type) {
	case nil:
		return fmt.Sprint("nil ", v == nil)
	case int:
		v++
		return fmt.Sprint("int ", v)
	case string:
		p := &v
		*p += "!"
		return "string " + v
	case error:
		return "error " + v.Error()
	case fmt.Stringer:
		return "stringer " + v.String()
	case []int, map[string]int:
		return fmt.Sprintf("%T", v)
	case func() int:
		return fmt.Sprint("func ", v())
	case holder[string]:
		return "holder " + v.get()
	case *cell[int]:
		v.v *= 2
		return fmt.Sprint("cell ", v.get())
	case [3]int:
		v[0] = 9
		return fmt.Sprint(v)
	default:
		return fmt.Sprintf("other %T", v)
	}
}

func kind[T any](v any) string {
	switch got := v.(type) {
	case T:
		return fmt.Sprintf("T %v", got)
	case []T:
		return fmt.Sprintf("list of T %v", len(got))
	}
	return "neither"
}

func chain(v any) string {
	out := ""
	for i := 0; i < 4; i++ {
		switch x := v.(type) {
		case int:
			v = fmt.Sprint(x)
			out += "i"
		case string:
			v = []string{x}
			out += "s"
		case []string:
			v = nil
			out += "l"
		default:
			out += "n"
		}
	}
	return out
}

func caught(f func()) {
	defer func() {
		r := recover()
		fmt.Printf("%T %v\n", r, r)
	}()
	f()
}

func same(a, b any) bool { return a == b }

func panics(panicked bool) string {
	panic := func(s string) string { return "no panic " + s }
	return panic(fmt.Sprint(panicked))
}

func main() {
	var e error = name("x")
	var s fmt.Stringer = level(3)
	var m maker = repeater{"ab"}
	var h holder[level] = hold(level(5))
	fmt.Println(e, s, m.of(2), h.get(), panics(true))
	errs := []error{name("a"), nil, errors.New("b"), &wrapped{e}}
	fmt.Println(len(errs), errs[1] == nil, errs[3], errors.Is(errs[3], e))
	mixed := map[any]any{1: "one", "two": 2, level(3): name("c"), 'x': nil, 1.5: uint8(7)}
	fmt.Println(mixed[1], mixed["two"], mixed[level(3)], mixed['x'], mixed[1.5], mixed[3])

	for _, v := range []any{nil, 1, "s", name("n"), level(1), []int{1}, map[string]int{}, func() int { return 7 }, hold("held"), hold(21), [3]int{1, 2, 3}, 2.5, struct{}{}} {
		fmt.Println(describe(v))
	}
	fmt.Println(kind[int](1), kind[int]([]int{1, 2}), kind[string](1), kind[error](e), kind[any](s))
	fmt.Println(chain(1))

	if n, ok := any(s).(level); ok && n > 2 {
		fmt.Println("level", n, ok)
	}
	_, ok := any(e).(fmt.Stringer)
	str, ok2 := any(s).(fmt.Stringer)
	none, ok3 := any(e).(maker)
	fmt.Println(ok, str, ok2, none == nil, ok3)

	fmt.Println(same("a", "a"), same(1, int64(1)), same(name("a"), "a"), same(nil, nil), any("t") == any("t"))
	fmt.Println("plain", 'c', 1<<3, 2.0, nil, true, "a"+"b", "tail\n", `raw "text"`)

	caught(func() { panic("text") })
	caught(func() { panic("joined " + fmt.Sprint(1)) })
	caught(func() { panic(name("named")) })
	caught(func() { panic(42) })
	caught(func() { panic(e) })
	caught(func() { panic(nil) })
	caught(func() { defer panic("later"); fmt.Println("first") })
	caught(func() { _ = any(e).(fmt.Stringer) })
	caught(func() { _ = any(s).(int) })
	caught(func() { _ = any(nil).(error) })
}

type wrapped struct{ inner error }

func (w *wrapped) Error() string { return "wrapped " + w.inner.Error() }
func (w *wrapped) Unwrap() error { return w.inner }
