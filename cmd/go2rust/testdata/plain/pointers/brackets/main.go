package main

import "fmt"

type label struct {
	text string
	size int
}

type crate struct {
	count int
	marks [3]int
	inner label
}

func set(c *crate) { (*c).count = 7 }

func raise(c *crate) { (*c).count++ }

func mark(c *crate, at int) { (*c).marks[at] = c.count }

func rename(l *label, text string) { (*l).text = text }

func inside(c *crate, text string) { rename(&(*c).inner, text) }

func grow(c *crate) { (&(*c).inner).swell() }

func clear(c *crate) { (*c) = crate{count: -1} }

func (l *label) swell() { (*l).size += 5 }

func read(c *crate) int { return (*c).count + (*c).marks[1] + (*c).inner.size }

func fresh() *crate {
	made := crate{count: 40}
	raise((&made))
	return (&made)
}

func main() {
	c := crate{}
	set(&c)
	raise(&c)
	mark(&c, 1)
	inside(&c, "boxed")
	grow(&c)
	fmt.Println(c.count, c.marks[0], c.marks[1], c.inner.text, c.inner.size, read(&c))
	raise((&c))
	(&c).inner.swell()
	fmt.Println(c.count, read((&c)))
	clear(&c)
	fmt.Println(c.count, read(&c), c.inner.text == "")
	made := fresh()
	raise((made))
	fmt.Println(made.count)
}
