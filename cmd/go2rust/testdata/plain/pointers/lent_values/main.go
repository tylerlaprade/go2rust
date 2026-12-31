package main

import "fmt"

type badge struct {
	name  string
	count int
}

func (b *badge) bump() int {
	b.count++
	b.name += "+"
	return b.count
}

func (b *badge) size(by int) int { return b.count*10 + by }

func (b *badge) show(text string) string { return b.name + text }

func (b badge) both(by int, other *badge) string {
	return fmt.Sprintf("%s %d %d %s", b.name, b.count, by, other.name)
}

func size(b *badge, by int) int { return b.count*10 + by }

func asked(b badge) int { return b.size(1) + size(&b, 2) + len(b.show("?")) }

func before(b *badge, was badge, name string) string {
	b.name = "new"
	return was.name + name
}

func after(was badge, by int) string { return fmt.Sprintf("%s%d %d", was.name, was.count, by) }

func whole(b *badge) int { return asked(*b) }

func change(b *badge, was badge) int {
	b.count = 50
	return was.count
}

func main() {
	b := badge{"pin", 1}
	fmt.Println(b.size(b.bump()))
	fmt.Println(size(&b, b.bump()))
	fmt.Println(asked(b), whole(&b))
	fmt.Println(before(&b, b, b.name))
	fmt.Println(b.name)
	fmt.Println(after(b, b.bump()))
	fmt.Println(b.show(b.name))
	fmt.Println(change(&b, b))
	fmt.Println(b.count)
	other := badge{"other", 3}
	fmt.Println(badge.both(other, 5, &b))
	fmt.Println(other.both(other.count, &other))
	for _, name := range []string{"a", "b"} {
		fmt.Println(before(&other, other, name))
	}
}
