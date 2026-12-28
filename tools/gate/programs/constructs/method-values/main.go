package main

import "fmt"

type counter struct {
	total int
}

func (c *counter) add(n int) {
	c.total += n
}

func (c counter) report() {
	fmt.Println("total:", c.total)
}

func each(numbers []int, do func(int)) {
	for _, n := range numbers {
		do(n)
	}
}

func main() {
	c := &counter{}
	each([]int{1, 2, 3}, c.add)
	report := c.report
	add := c.add
	add(4)
	report()
	c.report()

	addTo := (*counter).add
	addTo(c, 5)
	counter.report(*c)
	defer c.report()
	c.add(6)
}
