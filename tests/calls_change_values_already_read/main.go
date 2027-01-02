package main

import "fmt"

type item struct {
	name string
	n    int
}

type box struct {
	items []item
	nums  []int
	grid  [3]int
	next  *box
	count map[string]int
	n     int
}

var b *box

func reset() {
	b = &box{
		items: []item{{"one", 1}, {"two", 2}, {"three", 3}},
		nums:  []int{10, 20, 30},
		grid:  [3]int{1, 2, 3},
		next:  &box{n: 7, nums: []int{70}},
		count: map[string]int{"k": 1},
		n:     1,
	}
}

func bump() int {
	b.n++
	b.nums[0] += 100
	b.grid[1] += 100
	b.count["k"] += 100
	b.items[0].n += 100
	return b.n
}

func swap() int {
	b.nums = []int{-1, -2, -3}
	b.items = []item{{"new", -1}, {"newer", -2}, {"newest", -3}}
	b.next = &box{n: -7, nums: []int{-70}}
	b.n = 2
	return 5
}

func (b box) sum(n int) int    { return b.n + b.nums[0] + n }
func (b *box) add(n int) int   { return b.n + b.nums[0] + n }
func (i item) times(n int) int { return i.n * n }

type outer struct {
	*box
	name string
}

func three(a, c, d int) string { return fmt.Sprint(a, " ", c, " ", d) }

func show(name string) {
	fmt.Println(name, b.items, b.nums, b.grid, b.next.n, b.next.nums, b.count["k"], b.n)
	reset()
}

func main() {
	reset()
	fmt.Println(b.n, bump(), b.n)
	show("print")
	fmt.Println(three(b.nums[0], bump(), b.nums[0]))
	show("arguments")
	fmt.Println(b.nums[0] + swap() + b.nums[0])
	show("operands")
	b.nums = append(b.nums, b.nums[0], bump(), b.nums[0])
	show("append")
	b.nums = append(b.nums, swap())
	show("append to a replaced slice")
	b.nums[b.n] = swap()
	show("element")
	b.nums[1] += swap()
	show("element op")
	b.items[b.n].n = bump()
	show("element field")
	b.items[0].n += swap()
	show("element field op")
	b.next.n = swap()
	show("pointer field")
	b.next.n += swap()
	show("pointer field op")
	b.next.nums[0] = swap()
	show("pointer field element")
	b.count["k"] = b.count["k"] + bump()
	show("map element")
	b.count["k"] += bump()
	show("map element op")
	b.grid[b.n] = bump()
	show("array element")
	b.n, b.nums[b.n] = 2, 99
	show("pair")
	b.next, b.next.n = &box{n: 8}, 42
	show("pair through a replaced pointer")
	x, y := b.n, bump()
	fmt.Println(x, y)
	show("define")
	fmt.Println(b.sum(bump()))
	show("value receiver")
	fmt.Println(b.add(bump()))
	show("pointer receiver")
	fmt.Println(b.sum(swap()))
	show("replaced value receiver")
	fmt.Println(b.items[0].times(bump()), b.items[0].times(swap()))
	show("element receiver")
	o := outer{b, "outer"}
	fmt.Println(o.sum(bump()), o.add(bump()), o.next.sum(swap()))
	show("promoted receiver")
	sum, add := b.sum, b.add
	fmt.Println(sum(bump()), add(bump()))
	show("method values")
	n := 0
	inc := func() int { n++; return n }
	fmt.Println(n, inc(), n, inc(), n)
	n += inc() * 10
	fmt.Println(n)
	s := []int{1, 2, 3}
	i := 0
	i, s[i] = 2, 50
	fmt.Println(i, s)
	n, i = i, n
	fmt.Println(n, i)
	n, m := i, n
	fmt.Println(n, m)
	fmt.Println(deferred(3))
	fmt.Println(results())
}

func deferred(n int) (a, c int) {
	defer func() { a += 100 }()
	a, c = 1, 2
	if n > 2 {
		return c, a
	}
	return a, c
}

func results() (a int, s string) {
	defer func() { s += "!" }()
	a = 5
	return a + 1, fmt.Sprint(a)
}
