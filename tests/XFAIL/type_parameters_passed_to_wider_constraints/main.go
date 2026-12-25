package main

import (
	"cmp"
	"fmt"
	"maps"
	"slices"
	"strings"
)

type name string
type count int
type ratio float64

type text interface{ ~string }
type real interface{ ~int | ~float64 }
type whole interface{ ~int | ~int64 | ~uint8 }
type bytes interface{ ~string | ~[]byte }
type mixed interface{ ~int | ~string }
type nested interface{ real }
type narrowed interface {
	~int | ~string | ~float64
	~string | ~bool
}
type narrowedToReals interface {
	cmp.Ordered
	~int | ~float32 | ~complex128
}
type embeddedBytes interface{ bytes }
type titled interface {
	~string
	Title() string
}

func (n name) Title() string { return strings.ToUpper(string(n)) }

func largest[K ~string](k []K) K       { return slices.Max(k) }
func largestText[K text](k []K) K      { return slices.Max(k) }
func largestReal[N real](k []N) N      { return slices.Max(k) }
func largestNested[N nested](k []N) N  { return slices.Max(k) }
func largestInt[N ~int](k []N) N       { return slices.Max(k) }
func largestFloat[N ~float64](k []N) N { return max(slices.Min(k), k[0]) }
func largestExact[N float64](k []N) N  { return slices.Max(k) }
func largestMixed[M mixed](k []M) M    { return slices.Max(k) }
func largestTitled[T titled](k []T) string {
	return slices.Max(k).Title()
}
func largestNarrowed[T narrowed](k []T) T          { return slices.Max(k) }
func largestNarrowReal[T narrowedToReals](k []T) T { return slices.Max(k) + k[0] }

func sorted[M ~map[K]V, K ~string, V any](m M) []K { return slices.Sorted(maps.Keys(m)) }

func outer[K text](k []K) K         { return middle(k) }
func middle[K cmp.Ordered](k []K) K { return largestAny(k) }
func largestAny[K cmp.Ordered](k []K) K {
	m := k[0]
	for _, x := range k[1:] {
		if cmp.Less(m, x) {
			m = x
		}
	}
	return m
}
func twice[K ~string](k []K) K { return largest(k) + largestText(k) + outer(k) }

type number interface {
	~int | ~int64 | ~uint8 | ~float32 | ~float64
}
type anyNumber interface{ number | ~complex128 }

func sum[N number](xs ...N) (s N) {
	for _, x := range xs {
		s += x
	}
	return
}
func total[N anyNumber](xs ...N) (s N) {
	for _, x := range xs {
		s = s*1 + x - 0
	}
	return -s
}
func gcd[I whole](a, b I) I {
	for b != 0 {
		a, b = b, a%b
	}
	return a &^ 0
}
func sumInts[I ~int](xs ...I) I           { return sum(xs...) + total(xs...) + gcd(xs[0], xs[1]) }
func sumBytes[I ~uint8](a, b I) I         { return sum(a, b) + gcd(a, b) - total(a) }
func sumFloats[F ~float64](xs ...F) F     { return sum(xs...) * total(xs...) }
func sumComplex[C ~complex128](xs ...C) C { return total(xs...) }
func sumWhole[I whole](xs ...I) I         { return sum(xs...) + total(xs...) }

func countBytes[B bytes](b B) (n int) {
	for i := 0; i < len(b); i++ {
		n += int(b[i])
	}
	return n
}
func countText[S ~string](s S) int           { return countBytes(s) + countBytes(s[1:]) }
func countSlice[S ~[]byte](s S) int          { return countBytes(s) }
func countEmbedded[B embeddedBytes](s B) int { return countBytes(s) + len(s) + int(s[0]) }

type open interface{ any | ~int }

func first[T open](xs []T) T    { return xs[0] }
func firstInt[T ~int](xs []T) T { return first(xs) }

type list[E any] interface{ ~[]E | ~[3]E }

func length[E any, L list[E]](l L) int   { return len(l) }
func lengthSlice[S ~[]E, E any](s S) int { return length[E](s) }

func same[K comparable](a, b K) bool  { return a == b }
func sameText[K ~string](a, b K) bool { return same(a, b) }
func sameBool[B ~bool](a, b B) bool   { return same(a, b) && bool(a) }
func sameReal[R real](a, b R) bool    { return same(a, b) || cmp.Compare(a, b) == 0 }

type heap[K ~string | ~int] struct{ items []K }

func (h *heap[K]) push(k K) { h.items = append(h.items, k); slices.Sort(h.items) }
func (h *heap[K]) top() K   { return slices.Max(h.items) }

type index[K ~string, V real] struct {
	m map[K]V
}

func (x index[K, V]) keys() []K { return slices.Sorted(maps.Keys(x.m)) }
func (x index[K, V]) best() V   { return slices.Max(slices.Collect(maps.Values(x.m))) }

func main() {
	fmt.Println(largest([]string{"a", "b"}), largest([]name{"y", "x"}), largestText([]name{"q"}))
	fmt.Println(largestReal([]int{1, 3, 2}), largestReal([]ratio{1.5, 0.5}), largestNested([]count{4, 5}))
	fmt.Println(largestInt([]count{4, 9}), largestFloat([]ratio{4, 9}), largestExact([]float64{2, 8}))
	fmt.Println(largestMixed([]name{"m", "n"}), largestMixed([]count{7, 6}), largestTitled([]name{"tom", "ann"}))
	fmt.Println(largestNarrowed([]name{"m", "n"}), largestNarrowReal([]int{7, 6}), largestNarrowReal([]float32{7, 6.5}))
	fmt.Println(sorted(map[name]int{"b": 1, "a": 2, "c": 3}), sorted(map[string]bool{"z": true, "y": false}))
	fmt.Println(outer([]name{"i", "j"}), twice([]name{"u", "t"}))
	fmt.Println(sumInts(12, 18), sumInts(count(4), 6, 8), sumBytes(uint8(200), 100), sumFloats(1.5, 2.5), sumFloats(ratio(2)))
	fmt.Println(sumComplex(1i, 2), sumWhole(int64(5), 6), sumWhole(uint8(255), 3))
	fmt.Println(countText("hello"), countText(name("hi")), countSlice([]byte("abc")), countEmbedded("xyz"), countEmbedded([]byte{1, 2}))
	fmt.Println(lengthSlice([]int{1, 2}), length[int]([3]int{}))
	fmt.Println(sameText("a", "a"), sameText(name("a"), "b"), sameBool(true, true), sameReal(1, 2), sameReal(ratio(3), 3))
	fmt.Println(first([]string{"s"}), first([]error{nil}), firstInt([]count{3}))
	h := &heap[name]{}
	h.push("k")
	h.push("e")
	fmt.Println(h.items, h.top())
	x := index[name, ratio]{map[name]ratio{"one": 1, "half": .5}}
	fmt.Println(x.keys(), x.best())
	f := largest[name]
	fmt.Printf("%T %v\n", f, f([]name{"f"}))
}
