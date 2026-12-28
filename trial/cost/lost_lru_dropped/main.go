package main

import (
	"container/list"
	"fmt"
	"os"
	"strconv"
)

type entry struct{ key, value int }

type cache struct {
	size  int
	order *list.List
	items map[int]*list.Element
}

func newCache(size int) *cache { return &cache{size, list.New(), map[int]*list.Element{}} }

func (c *cache) put(key, value int) {
	if e, ok := c.items[key]; ok {
		c.order.MoveToFront(e)
		e.Value.(*entry).value = value
		return
	}
	c.items[key] = c.order.PushFront(&entry{key, value})
	if c.order.Len() > c.size {
		last := c.order.Back()
		c.order.Remove(last)
		delete(c.items, last.Value.(*entry).key)
	}
}

func once(i int) int {
	c := newCache(100)
	for j := range 100 {
		c.put(j, i)
	}
	return c.order.Len()
}

func main() {
	n, _ := strconv.Atoi(os.Args[1])
	total := 0
	for i := range n {
		total += once(i)
	}
	fmt.Println(total)
}
