package main

import "fmt"

type badge struct {
	name  string
	count int
}

func (b *badge) Into(by int) int {
	b.count += by
	return b.count
}

func (b *badge) TryInto() int { return b.count * 2 }

func (b *badge) Clone() badge {
	b.count++
	return badge{b.name + "'", b.count + 100}
}

func (b *badge) Eq(count int) bool {
	b.count++
	return b.count == count
}

func (b badge) Label() string {
	b.name += "!"
	return b.name
}

type copied struct {
	name string
}

func (c copied) Clone() copied { return copied{c.name + " again"} }

func (c copied) Loud() string {
	c.name += "!"
	return c.name
}

type holder struct {
	inner badge
}

func (c *holder) open() int { return c.inner.Into(1) + c.inner.TryInto() }

func through(b *badge) (int, int) {
	n := b.Into(b.count)
	return n, b.TryInto()
}

func named(c *copied) string { return c.Loud() + (*c).Loud() + c.Clone().name }

func main() {
	b := badge{"pin", 1}
	fmt.Println(b.Into(2))
	fmt.Println(b.TryInto())
	fmt.Println(b.Into(b.count))
	fmt.Println(b.Into(b.Into(1)))
	n, twice := through(&b)
	fmt.Println(n, twice)
	fmt.Println(b.count)
	other := b.Clone()
	fmt.Println(other.name, other.count)
	fmt.Println(b.name, b.count)
	fmt.Println(b.Eq(5))
	fmt.Println(b.count)
	made := &badge{"made", 4}
	fmt.Println(made.Label(), made.name)
	fmt.Println(made.Into(1))
	fmt.Println(made.TryInto())
	box := holder{badge{"inside", 7}}
	fmt.Println(box.open())
	fmt.Println(box.inner.count)
	c := &copied{"c"}
	fmt.Println(named(c), c.Loud(), c.name)
	for _, each := range []copied{{"x"}, {"y"}} {
		kept := each
		each.name += "?"
		fmt.Println(kept.name, each.name, each.Clone().name, named(&each))
	}
}
