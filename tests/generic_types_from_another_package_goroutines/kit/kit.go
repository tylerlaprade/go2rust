// Package kit declares a generic cache guarded by a mutex and a generic
// result type, for its importer's goroutines.
package kit

import (
	"sort"
	"sync"
)

type Cache[K comparable, V any] struct {
	mu    sync.Mutex
	items map[K]V
	hits  int
}

func NewCache[K comparable, V any]() *Cache[K, V] {
	return &Cache[K, V]{items: make(map[K]V)}
}

func (c *Cache[K, V]) GetOrSet(k K, make func() V) V {
	c.mu.Lock()
	defer c.mu.Unlock()
	if v, ok := c.items[k]; ok {
		c.hits++
		return v
	}
	v := make()
	c.items[k] = v
	return v
}

func (c *Cache[K, V]) Hits() int {
	c.mu.Lock()
	defer c.mu.Unlock()
	return c.hits
}

type Result[T any] struct {
	Val T
	Err error
}

func Collect[T any](ch <-chan Result[T]) ([]T, int) {
	var vals []T
	errs := 0
	for r := range ch {
		if r.Err != nil {
			errs++
			continue
		}
		vals = append(vals, r.Val)
	}
	return vals, errs
}

func SortedKeys[K interface{ ~string | ~int }, V any](c *Cache[K, V]) []K {
	c.mu.Lock()
	defer c.mu.Unlock()
	keys := make([]K, 0, len(c.items))
	for k := range c.items {
		keys = append(keys, k)
	}
	sort.Slice(keys, func(i, j int) bool { return keys[i] < keys[j] })
	return keys
}
