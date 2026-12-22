package main

import (
	"cmp"
	"fmt"
	"slices"
)

type node[K comparable, V any] struct {
	key        K
	value      V
	prev, next *node[K, V]
}

// Cache keeps the most recently used entries, up to its capacity.
type Cache[K comparable, V any] struct {
	capacity int
	items    map[K]*node[K, V]
	root     node[K, V] // root.next is the newest, root.prev the oldest
	onEvict  func(K, V)
}

func NewCache[K comparable, V any](capacity int, onEvict func(K, V)) *Cache[K, V] {
	c := &Cache[K, V]{capacity: capacity, items: map[K]*node[K, V]{}, onEvict: onEvict}
	c.root.prev = &c.root
	c.root.next = &c.root
	return c
}

func (c *Cache[K, V]) unlink(n *node[K, V]) {
	n.prev.next = n.next
	n.next.prev = n.prev
}

func (c *Cache[K, V]) pushFront(n *node[K, V]) {
	n.prev, n.next = &c.root, c.root.next
	n.prev.next = n
	n.next.prev = n
}

// Get returns the value for key and marks it as just used.
func (c *Cache[K, V]) Get(key K) (V, bool) {
	n, ok := c.items[key]
	if !ok {
		var zero V
		return zero, false
	}
	c.unlink(n)
	c.pushFront(n)
	return n.value, true
}

func (c *Cache[K, V]) Put(key K, value V) {
	if n, ok := c.items[key]; ok {
		n.value = value
		c.unlink(n)
		c.pushFront(n)
		return
	}
	// Make room before adding, so the map never exceeds the capacity.
	if len(c.items) >= c.capacity {
		oldest := c.root.prev
		c.unlink(oldest)
		delete(c.items, oldest.key)
		if c.onEvict != nil {
			c.onEvict(oldest.key, oldest.value)
		}
	}
	n := &node[K, V]{key: key, value: value}
	c.items[key] = n
	c.pushFront(n)
}

func (c *Cache[K, V]) Each(yield func(K, V) bool) {
	for n := c.root.next; n != &c.root; n = n.next {
		if !yield(n.key, n.value) {
			return
		}
	}
}

type Number interface {
	~int | ~int64 | ~float64
}

func Sum[T Number](values []T) T {
	var total T
	for _, v := range values {
		total += v
	}
	return total
}

func Map[T, U any](values []T, f func(T) U) []U {
	out := make([]U, 0, len(values))
	for _, v := range values {
		out = append(out, f(v))
	}
	return out
}

func SortedKeys[M ~map[K]V, K cmp.Ordered, V any](m M) []K {
	keys := make([]K, 0, len(m))
	for k := range m {
		keys = append(keys, k)
	}
	slices.Sort(keys)
	return keys
}

type Celsius float64

func main() {
	cache := NewCache(2, func(key string, value int) {
		fmt.Println("evicted", key, value)
	})
	cache.Put("one", 1)
	cache.Put("two", 2)
	cache.Get("one")
	cache.Put("three", 3)
	_, found := cache.Get("two")
	fmt.Println("two found:", found)
	for key, value := range cache.Each {
		fmt.Println(key, value)
	}

	fmt.Println(Sum([]int{1, 2, 3}), Sum([]Celsius{20.5, 1.25}))
	fmt.Println(Map([]int{1, 2, 3}, func(n int) string { return fmt.Sprint(n * n) }))
	fmt.Println(SortedKeys(map[string]bool{"b": true, "a": false, "c": true}))
}
