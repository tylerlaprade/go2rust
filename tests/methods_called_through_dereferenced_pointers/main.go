package main

import "fmt"

type Counter struct {
	Value int
	Hits  []int
}

func (c *Counter) Set(value int) {
	c.Value = value
	c.Hits = append(c.Hits, value)
}

func (c *Counter) Reset() { *c = Counter{Value: -1} }

func (c Counter) Double() int { return c.Value * 2 }

type Box struct{ C *Counter }

func main() {
	c := &Counter{Value: 2}
	(*c).Set(c.Value + 1)
	(*c).Set((*c).Double())
	fmt.Println(c.Value, c.Hits, (*c).Double())

	alias := c
	(*alias).Reset()
	fmt.Println(c.Value, c.Hits == nil, alias == c)

	set := (*c).Set
	set(10)
	set(c.Value + 5)
	fmt.Println(c.Value, c.Hits)

	b := Box{C: &Counter{}}
	(*b.C).Set(7)
	(*(b.C)).Set(b.C.Value * 3)
	pp := &b.C
	(**pp).Set(1)
	fmt.Println(b.C.Value, b.C.Hits)
}
