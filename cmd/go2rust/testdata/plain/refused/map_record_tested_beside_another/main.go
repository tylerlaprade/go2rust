package main

import "fmt"

type item struct {
	name  string
	count int
	notes []string
}

func (i *item) add(n int) { i.count += n }

func (i *item) show() string { return fmt.Sprintf("%s %d", i.name, i.count) }

func (i *item) late(n int) int {
	fmt.Println("late")
	return i.count + n
}

type box struct {
	items map[string]*item
	total int
}

func (b *box) clear() { b.items = map[string]*item{} }

func (b *box) drop(k string) int { delete(b.items, k); return 1 }

func makes() *item { return &item{name: "made"} }

func fill() *box {
	b := &box{items: map[string]*item{}}
	b.items["a"] = &item{name: "a", count: 1}
	b.items["b"] = &item{name: "b", count: 2}
	return b
}

func main() {
	b := fill()
	fmt.Println(len(b.items))
	a, ok := b.items["a"]
	if !ok || a.count < 1 {
		return
	}
	a.add(1)
	fmt.Println(a.count)
}
