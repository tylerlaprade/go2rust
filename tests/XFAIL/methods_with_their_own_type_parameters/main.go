package main

import (
	"errors"
	"fmt"
	"reflect"
	"runtime"
	"strings"
)

type Number interface {
	~int | ~int64 | ~float64
}

type Rand struct{ state uint64 }

func (r *Rand) next() uint64 {
	r.state = r.state*6364136223846793005 + 1442695040888963407
	return r.state >> 33
}

func (r *Rand) Below[N Number](n N) N {
	if n <= 0 {
		panic("Below needs a positive limit")
	}
	return N(r.next() % uint64(n))
}

func (r Rand) Name() string { return "rand" }

type Box[T any] struct{ value T }

func (b Box[T]) Map[U any](f func(T) U) Box[U] {
	return Box[U]{f(b.value)}
}

func (b *Box[T]) Fold[A any, R ~[]A](start R, step func(R, T) R, times ...int) R {
	n := 1
	for _, t := range times {
		n += t
	}
	for range n {
		start = step(start, b.value)
	}
	return start
}

func (b Box[T]) Describe[L any](label L) string {
	type pair struct {
		label L
		value T
	}
	return fmt.Sprintf("%T %+v", pair{}, pair{label, b.value})
}

type Outer struct {
	*Rand
	Box[string]
}

type Celsius float64

type Text string

type Raw []byte

func Shout[S ~[]byte | ~string](s S) S {
	return S(strings.ToUpper(string(s)))
}

func Tail[S ~[]byte | ~string](s S, n int) (S, byte, int) {
	return s[n:], s[n], len(s)
}

func (r *Rand) Caller[T any](t T) string {
	pc, _, _, _ := runtime.Caller(0)
	inner := func() string {
		pc, _, _, _ := runtime.Caller(0)
		return runtime.FuncForPC(pc).Name()
	}
	return runtime.FuncForPC(pc).Name() + " " + inner()
}

func (b Box[T]) Try[E error](run func(T) error) (found E, ok bool) {
	defer func() {
		if r := recover(); r != nil {
			fmt.Println("recovered:", r)
			ok = false
		}
	}()
	ok = errors.As(run(b.value), &found)
	return
}

type notFound struct{ key string }

func (n notFound) Error() string { return n.key + " not found" }

func main() {
	r := &Rand{7}
	fmt.Println(r.Below(10), r.Below[int64](1000), r.Below(2.5), r.Below(Celsius(40)))

	below := r.Below[int]
	r.state = 7
	fmt.Println(below(10))
	expr := (*Rand).Below[int64]
	fmt.Println(expr(r, 1000))

	b := Box[int]{21}
	fmt.Println(b.Map(func(n int) string { return strings.Repeat("ab", n/7) }))
	fmt.Println(b.Map(func(n int) float64 { return float64(n) / 2 }).Map(func(f float64) []float64 { return []float64{f, -f} }))
	fmt.Println(b.Fold([]string{"start"}, func(all []string, n int) []string { return append(all, fmt.Sprint(n)) }, 1, 1))
	fmt.Println(b.Describe("age"), b.Describe(1.5))

	o := Outer{r, Box[string]{"inner"}}
	fmt.Println(o.Below(3), o.Map(func(s string) int { return len(s) }))

	var named interface{ Name() string } = r
	fmt.Println(named.Name())
	_, generic := any(r).(interface{ Below(int) int })
	fmt.Println("satisfies an interface:", generic)
	t := reflect.TypeOf(r)
	for i := range t.NumMethod() {
		fmt.Println("method", t.Method(i).Name)
	}

	e, ok := Box[string]{"disk"}.Try[notFound](func(s string) error { return fmt.Errorf("opening: %w", notFound{s}) })
	fmt.Println(e, ok)
	_, ok = Box[string]{"disk"}.Try[notFound](func(s string) error { panic("broken " + s) })
	fmt.Println(ok)

	fmt.Println(r.Caller(1))

	fmt.Println(Shout(Text("text")), string(Shout(Raw("raw"))), Shout("plain"))
	text, at, n := Tail(Text("celsius"), 3)
	fmt.Println(text, at, n)
	raw, at, n := Tail(Raw("celsius"), 5)
	fmt.Println(raw, at, n)
	fmt.Printf("%T %T\n", text, raw)

	done := make(chan string)
	go func() {
		defer close(done)
		defer b.Map(func(n int) bool { done <- "deferred"; return n > 0 })
		done <- "running"
	}()
	for s := range done {
		fmt.Println(s)
	}
	defer func() { fmt.Println(recover()) }()
	r.Below(-1)
}
