// Package coll is a package of generic helpers: generics calling generics,
// a constraint of its own, an unexported generic helper and a generic type.
// Its importer copies each function it calls, written for its types.
package coll

import "strings"

type Number interface {
	~int | ~int64 | ~float64
}

type Pair[K comparable, V any] struct {
	Key K
	Val V
}

func Map[T, U any](xs []T, f func(T) U) []U {
	out := make([]U, 0, len(xs))
	for _, x := range xs {
		out = append(out, f(x))
	}
	return out
}

func Filter[T any](xs []T, keep func(T) bool) []T {
	var out []T
	for _, x := range xs {
		if keep(x) {
			out = append(out, x)
		}
	}
	return out
}

func Sum[T Number](xs []T) T {
	var t T
	for _, x := range xs {
		t += x
	}
	return t
}

func Mean[T Number](xs []T) float64 {
	if len(xs) == 0 {
		return 0
	}
	return float64(Sum(xs)) / float64(len(xs))
}

func GroupBy[T any, K comparable](xs []T, key func(T) K) map[K][]T {
	out := map[K][]T{}
	for _, x := range xs {
		k := key(x)
		out[k] = append(out[k], x)
	}
	return out
}

func Zip[K comparable, V any](ks []K, vs []V) []Pair[K, V] {
	n := min(len(ks), len(vs))
	out := make([]Pair[K, V], n)
	for i := 0; i < n; i++ {
		out[i] = Pair[K, V]{ks[i], vs[i]}
	}
	return out
}

func clamp[T Number](x, lo, hi T) T {
	if x < lo {
		return lo
	}
	if x > hi {
		return hi
	}
	return x
}

func ClampAll[T Number](xs []T, lo, hi T) []T {
	return Map(xs, func(x T) T { return clamp(x, lo, hi) })
}

func Join[T any](xs []T, show func(T) string) string {
	return strings.Join(Map(xs, show), ",")
}

var calls int

func Counted[T any](x T) T {
	calls++
	return x
}

func Calls() int { return calls }
