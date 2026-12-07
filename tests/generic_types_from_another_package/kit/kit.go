// Package kit declares generic types, with methods, a constructor, a
// constraint with a method and a generic type built on another, for its
// importer to instantiate with its own types and the predeclared ones.
package kit

import (
	"fmt"
	"sort"
	"strings"
)

type Stack[T any] struct{ items []T }

func (s *Stack[T]) Push(v T) { s.items = append(s.items, v) }

func (s *Stack[T]) Pop() (T, bool) {
	var zero T
	if len(s.items) == 0 {
		return zero, false
	}
	v := s.items[len(s.items)-1]
	s.items = s.items[:len(s.items)-1]
	return v, true
}

func (s *Stack[T]) Len() int { return len(s.items) }

type Set[K comparable] map[K]struct{}

func (s Set[K]) Add(k K)      { s[k] = struct{}{} }
func (s Set[K]) Has(k K) bool { _, ok := s[k]; return ok }

type Pair[A, B any] struct {
	First  A
	Second B
}

func (p Pair[A, B]) String() string { return fmt.Sprintf("(%v, %v)", p.First, p.Second) }

func MakePair[A, B any](a A, b B) Pair[A, B] { return Pair[A, B]{a, b} }

type Keyed interface {
	Key() string
}

type Index[T Keyed] struct {
	byKey map[string]T
	order Stack[string]
}

func NewIndex[T Keyed]() *Index[T] { return &Index[T]{byKey: map[string]T{}} }

func (ix *Index[T]) Put(v T) {
	if _, ok := ix.byKey[v.Key()]; !ok {
		ix.order.Push(v.Key())
	}
	ix.byKey[v.Key()] = v
}

func (ix *Index[T]) Get(k string) (T, bool) {
	v, ok := ix.byKey[k]
	return v, ok
}

func (ix *Index[T]) Keys() string {
	keys := make([]string, 0, len(ix.byKey))
	for k := range ix.byKey {
		keys = append(keys, k)
	}
	sort.Strings(keys)
	return strings.Join(keys, ",")
}
