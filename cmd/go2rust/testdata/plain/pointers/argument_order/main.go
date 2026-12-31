package main

import "fmt"

type badge struct {
	name  string
	count int
}

func (b *badge) bump() int {
	b.count++
	return b.count
}

func (b *badge) grow(by int) int {
	b.count += by
	return b.count
}

func (b *badge) add(first, second int) int {
	b.count += first*100 + second
	return b.count
}

func (b *badge) nest() int { return b.grow(b.bump()) }

func rename(b *badge, name string) { b.name = name }

func title(b *badge) string {
	b.count++
	return b.name + "!"
}

func take(first int, b *badge, last int) int {
	b.count += 1000
	return first*10 + last
}

func pair(first int, b *badge, middle int, last int) int {
	b.count++
	return first*100 + middle*10 + last
}

func double(b *badge) *badge {
	b.count *= 2
	return &badge{b.name, b.count}
}

func join(a, b *badge, count int) int {
	a.count += b.count
	b.count = 0
	return a.count*100 + count
}

func say(n int) int {
	fmt.Println("say", n)
	return n
}

func main() {
	b := badge{"pin", 1}
	fmt.Println(take(b.bump(), &b, b.count))
	b.count = 1
	fmt.Println(take(b.count, &b, b.bump()))
	b.count = 1
	first := take(b.bump(), &b, b.bump())
	fmt.Println(first, b.count)
	b.count = 1
	fmt.Println(pair(b.count, &b, b.bump(), b.count))
	fmt.Println(pair(say(1), &b, say(2), b.count))
	b.count = 1
	fmt.Println(b.grow(b.bump()))
	fmt.Println(b.count)
	b.grow(b.bump())
	fmt.Println(b.count)
	fmt.Println("nested", b.nest())
	fmt.Println(b.add(b.bump(), b.bump()))
	fmt.Println(b.count)
	fmt.Println(b.add(b.count, b.bump()))
	fmt.Println(b.count)
	rename(&b, title(&b))
	fmt.Println(b.name, b.count)
	b.count = 3
	other := badge{"other", 5}
	fmt.Println(join(&other, double(&b), b.count))
	fmt.Println(b.count, other.count)
	list := []badge{{"zero", 0}, {"one", 10}}
	list[0].grow(list[1].count)
	list[1].grow(list[0].bump())
	fmt.Println(list[0].count, list[1].count)
}
