package main

import "fmt"

type badge struct {
	name  string
	count int
}

type pair struct{ left, right badge }

type mark struct{ at int }

func (m *mark) raise() { m.at++ }

func rename(b *badge, name string) {
	b.name = name
	b.count++
}

func same(b *badge, name string) bool {
	b.count++
	return b.name == name
}

func alike(a, b *badge) bool { return a.name == b.name }

func swap(a, b *badge) {
	held := *a
	*a = *b
	*b = held
}

func (b *badge) bump() int {
	b.count++
	return b.count
}

func (b *badge) grow(by int) int {
	b.count += by
	return b.count
}

func (b badge) loud() string {
	b.count += 100
	return b.name + "!"
}

func twice(b *badge) *badge {
	made := &badge{b.name + b.name, b.count}
	made.bump()
	return made
}

func pick(first bool) *badge {
	if first {
		return &badge{name: "first"}
	}
	other := badge{"other", 3}
	rename(&other, other.name+" one")
	return &other
}

func main() {
	b := badge{"pin", 1}
	rename(&b, b.name+"s")
	fmt.Println(b.name, b.count)
	p := &badge{"cap", 5}
	rename(p, p.name)
	fmt.Println(p.name, p.count)
	fmt.Println(same(p, p.name), alike(p, p), alike(&b, p))
	fmt.Println(p.grow(p.count), p.grow(p.bump()))
	fmt.Println(p.count+1, p.bump())
	sum := p.count + p.bump()
	fmt.Println(sum, p.count)
	fmt.Println(p.loud(), p.count)
	both := pair{b, *p}
	swap(&both.left, &both.right)
	both.left.bump()
	fmt.Println(both.left.name, both.left.count, both.right.name, both.right.count, b.name)
	fmt.Println(twice(p).name, twice(p).grow(1), pick(true).name, pick(false).name)
	list := []badge{b, *p}
	for i, item := range list {
		item.bump()
		fmt.Println(i, item.count)
	}
	for _, item := range list {
		fmt.Println(item.count, alike(&item, &b))
	}
	for _, m := range []mark{{4}, {7}} {
		m.raise()
		fmt.Println(m.at)
	}
	list[1].bump()
	rename(&list[0], "listed")
	fmt.Println(list[0].name, list[0].count, list[1].count, b.name)
}
