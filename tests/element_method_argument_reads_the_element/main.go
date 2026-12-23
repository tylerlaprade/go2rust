package main

import "fmt"

type item struct {
	n int
}

func (i *item) add(n int) {
	i.n += n
}

func (i *item) addBoth(a, b int) int {
	i.n += a * b
	return i.n
}

type count int

func (c *count) add(n count) {
	*c += n
}

func main() {
	items := make([]item, 3)
	items[1].add(items[1].n + 2)
	items[1].add(items[1].n)
	fmt.Println(items[1].addBoth(items[1].n, items[1].n+1), items)

	var fixed [2]item
	fixed[0].add(fixed[0].n + 5)
	fmt.Println(fixed)

	counts := []count{1, 2}
	counts[1].add(counts[1])
	counts[0].add(counts[1] + counts[0])
	fmt.Println(int(counts[0]), int(counts[1]))
}
