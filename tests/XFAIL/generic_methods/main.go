package main

import (
	"fmt"
	"math/rand/v2"
	"strconv"
)

type List[T any] struct{ items []T }

func (l *List[T]) Add(items ...T) *List[T] {
	l.items = append(l.items, items...)
	return l
}

func (l *List[T]) Map[U any](f func(T) U) *List[U] {
	out := &List[U]{}
	for _, item := range l.items {
		out.Add(f(item))
	}
	return out
}

func (l List[T]) Fold[A any](start A, f func(A, T) A) A {
	for _, item := range l.items {
		start = f(start, item)
	}
	return start
}

type Scale int

type number interface{ ~int | ~float64 }

func (s Scale) Times[N number](n N) N { return N(s) * n }

func (s *Scale) Set[N number](n N) { *s = Scale(n) }

func (s Scale) Pair[A, B any](a A, b B) string {
	return fmt.Sprintf("%d %T:%v %T:%v", s, a, a, b, b)
}

type Labeled struct {
	List[string]
	*Scale
}

func main() {
	numbers := (&List[int]{}).Add(1, 2, 3)
	texts := numbers.Map(strconv.Itoa)
	fmt.Println(texts.items, len(texts.items))
	fmt.Println(numbers.Map[float64](func(n int) float64 { return float64(n) / 2 }).items)
	fmt.Println(numbers.Fold("", func(s string, n int) string { return s + fmt.Sprint(n) }))
	fmt.Println(numbers.Fold(0, func(sum, n int) int { return sum + n }))

	scale := Scale(3)
	fmt.Println(scale.Times(1.5), scale.Times(7))
	scale.Set(4.9)
	fmt.Println(scale.Pair("a", []int{1}))
	double := scale.Times[int]
	scale = 10
	fmt.Println(double(2), Scale.Times[float64](scale, 0.25))
	(*Scale).Set[int](&scale, 6)

	labeled := Labeled{Scale: &scale}
	labeled.Add("x", "yy")
	fmt.Println(labeled.Map(func(s string) int { return len(s) }).items, labeled.Times(2))

	r := rand.New(rand.NewPCG(1, 2))
	fmt.Println(r.N(10), r.N(int64(1000)), r.N(uint8(200)))
}
