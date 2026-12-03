// Generic containers and helpers: an ordered tree, a stack, a result type,
// SumBy and GroupBy, cmp.Ordered max over strings, and the slices and maps
// packages.
package main

import (
	"cmp"
	"errors"
	"fmt"
	"maps"
	"slices"
	"sort"
	"strings"
)

type Ordered interface {
	~int | ~int64 | ~float64 | ~string
}

type Tree[K Ordered, V any] struct {
	root *node[K, V]
	size int
}

type node[K Ordered, V any] struct {
	key         K
	val         V
	left, right *node[K, V]
}

func (t *Tree[K, V]) Put(k K, v V) {
	t.root = t.put(t.root, k, v)
}

func (t *Tree[K, V]) put(n *node[K, V], k K, v V) *node[K, V] {
	if n == nil {
		t.size++
		return &node[K, V]{key: k, val: v}
	}
	switch {
	case k < n.key:
		n.left = t.put(n.left, k, v)
	case k > n.key:
		n.right = t.put(n.right, k, v)
	default:
		n.val = v
	}
	return n
}

func (t *Tree[K, V]) Get(k K) (V, bool) {
	n := t.root
	for n != nil {
		if k < n.key {
			n = n.left
		} else if k > n.key {
			n = n.right
		} else {
			return n.val, true
		}
	}
	var zero V
	return zero, false
}

func (t *Tree[K, V]) Walk(fn func(K, V) bool) {
	var walk func(n *node[K, V]) bool
	walk = func(n *node[K, V]) bool {
		if n == nil {
			return true
		}
		return walk(n.left) && fn(n.key, n.val) && walk(n.right)
	}
	walk(t.root)
}

type Number interface{ ~int | ~float64 }

func SumBy[T any, N Number](xs []T, f func(T) N) N {
	var s N
	for _, x := range xs {
		s += f(x)
	}
	return s
}

func GroupBy[T any, K comparable](xs []T, key func(T) K) map[K][]T {
	out := make(map[K][]T)
	for _, x := range xs {
		k := key(x)
		out[k] = append(out[k], x)
	}
	return out
}

type Result[T any] struct {
	Val T
	Err error
}

func Try[T any](f func() (T, error)) Result[T] {
	v, err := f()
	return Result[T]{v, err}
}

func (r Result[T]) OrElse(d T) T {
	if r.Err != nil {
		return d
	}
	return r.Val
}

type Celsius float64
type Item struct {
	Name  string
	Cat   string
	Price int
}

type Stack[T any] []T

func (s *Stack[T]) Push(v T) { *s = append(*s, v) }
func (s *Stack[T]) Pop() (T, error) {
	var zero T
	if len(*s) == 0 {
		return zero, errors.New("empty stack")
	}
	v := (*s)[len(*s)-1]
	*s = (*s)[:len(*s)-1]
	return v, nil
}

func MaxOf[T cmp.Ordered](first T, rest ...T) T {
	m := first
	for _, r := range rest {
		m = max(m, r)
	}
	return m
}

func main() {
	var t Tree[string, int]
	for i, w := range strings.Fields("pear apple fig apple kiwi banana fig") {
		old, _ := t.Get(w)
		t.Put(w, old+i)
	}
	var parts []string
	t.Walk(func(k string, v int) bool {
		parts = append(parts, fmt.Sprintf("%s=%d", k, v))
		return k < "kiwi"
	})
	fmt.Println(parts, t.size)

	temps := Tree[Celsius, string]{}
	temps.Put(36.6, "normal")
	temps.Put(-5, "cold")
	temps.Put(100, "boiling")
	v, ok := temps.Get(-5)
	_, ok2 := temps.Get(1)
	fmt.Println(v, ok, ok2)

	items := []Item{{"pen", "office", 3}, {"desk", "furniture", 120}, {"clip", "office", 1}, {"lamp", "furniture", 40}}
	fmt.Println(SumBy(items, func(i Item) int { return i.Price }), SumBy(items, func(i Item) float64 { return float64(i.Price) / 2 }))
	groups := GroupBy(items, func(i Item) string { return i.Cat })
	cats := slices.Sorted(maps.Keys(groups))
	for _, c := range cats {
		names := []string{}
		for _, i := range groups[c] {
			names = append(names, i.Name)
		}
		fmt.Println(c, names)
	}
	slices.SortFunc(items, func(a, b Item) int { return cmp.Compare(b.Price, a.Price) })
	fmt.Println(items[0].Name, slices.IndexFunc(items, func(i Item) bool { return i.Name == "clip" }))
	sort.Slice(items, func(i, j int) bool { return items[i].Name < items[j].Name })
	fmt.Println(items)

	r1 := Try(func() (int, error) { return 42, nil })
	r2 := Try(func() (int, error) { return 0, errors.New("nope") })
	fmt.Println(r1.OrElse(-1), r2.OrElse(-1), r2.Err)

	var st Stack[rune]
	for _, c := range "go!" {
		st.Push(c)
	}
	for {
		c, err := st.Pop()
		if err != nil {
			fmt.Println(err)
			break
		}
		fmt.Print(string(c))
	}
	fmt.Println(MaxOf(3, 9, 2), MaxOf("b", "a"), MaxOf(1.5))
	xs := []int{5, 2, 8, 2}
	slices.Sort(xs)
	xs = slices.Compact(xs)
	idx, found := slices.BinarySearch(xs, 8)
	fmt.Println(xs, idx, found, slices.Contains(xs, 3))
}
