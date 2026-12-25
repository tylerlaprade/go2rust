package main

import "fmt"

type node struct {
	n    int
	s    []int
	next *node
}

func (u node) val(a int) int { return u.n*100 + a }

var base = 1

func bump() int { base++; return base }

var total = base*10 + bump()
var list = []int{base, bump()}
var table = map[int]int{base: bump()}
var lit = func(p *node) int { return p.n*10 + p.up() }
var pairA, pairB = base, bump()

func (u *node) up() int { u.n++; return u.n }

func guard(name string, f func()) {
	defer func() { fmt.Println(name, "panic:", recover()) }()
	f()
}

func results(p *node) (int, int) { return p.n, p.up() }
func named(p *node) (a, b int) {
	defer func() { a += 100 }()
	return p.n, p.up()
}

func gen[T any](p *node, f func(int) T) T { return f(p.n*10 + p.up()) }

func main() {
	fmt.Println(total, list, table, pairA, pairB, base)
	p := &node{n: 1}
	fmt.Println(lit(p))
	p = &node{n: 1}
	ok := p.n > 0 && p.n*10+p.up() == 22
	fmt.Println("and", ok, p.n)
	ok = p.n < 0 || p.n*10+p.up() == 33
	fmt.Println("or", ok, p.n)
	switch {
	case p.n*10+p.up() == 44:
		fmt.Println("case new")
	default:
		fmt.Println("case old", p.n)
	}
	switch 55 {
	case 1, p.n*10 + p.up():
		fmt.Println("tag new")
	default:
		fmt.Println("tag old", p.n)
	}
	if p.n < 0 {
	} else if p.n*10+p.up() == 66 {
		fmt.Println("elseif new")
	}
	for i := p.n*10 + p.up(); i < p.n*10+p.up(); i += p.n*10 + p.up() {
		fmt.Println("for", i, p.n)
		if p.n > 20 {
			break
		}
	}
	fmt.Println(results(p))
	fmt.Println(named(p))
	fmt.Println(gen(p, func(i int) string { return fmt.Sprint(i, "g") }))
	func() { fmt.Println("lit", p.n, p.up()) }()
	defer fmt.Println("defer", p.n, p.up())
	x := []any{p.n, p.up(), []int{p.n, p.up()}, node{n: p.n, s: []int{p.up()}}, map[string]int{"a": p.n, "b": p.up()}}
	fmt.Println(x...)
	for i := range p.s[p.n-p.n : 0*p.up()] {
		fmt.Println(i)
	}
	for i := range []int{p.n, p.up()} {
		fmt.Println("range", i, p.n)
	}
	c := make(chan int, 4)
	c <- p.n*10 + p.up()
	fmt.Println(<-c)
	select {
	case c <- p.n*10 + p.up():
	}
	fmt.Println(<-c)
	switch v := any(p.n*10 + p.up()).(type) {
	case int:
		fmt.Println("typeswitch", v)
	}
	var w struct{ a [2]int }
	w.a[p.n-p.n], p.n = p.up(), 40
	fmt.Println(w, p.n)
	go func(a, b int) { c <- a*1000 + b }(p.n, p.up())
	fmt.Println(<-c)
	var i any = p.n
	fmt.Println("eq", i == any(p.n-1+p.up()-p.n), any(p.n) == any(p.up()), i != p.up())
	fmt.Println(p.val(p.up()), (*p).val(p.up()), node.val(*p, p.up()))
	m := p.val
	fmt.Println(m(p.up()), (*node).val(p, p.up()))
	var e *node
	zero, five := 0, 5
	s := []int{1, 2, 3}
	guard("iface-concrete", func() { fmt.Println(any(e.n) == 1/zero) })
	guard("concrete-iface", func() { fmt.Println(1/zero == any(e.n)) })
	guard("concrete-iface2", func() { fmt.Println(s[five] == any(1/zero)) })
	guard("iface var", func() { fmt.Println(i == s[five], e.n) })
	guard("method expr", func() { fmt.Println((*node).val(e, 1/zero)) })
	guard("method value", func() { f := e.val; fmt.Println(f(1 / zero)) })
	guard("go", func() { go e.val(1 / zero) })
	guard("return pair", func() { f := func() (int, int) { return s[five], e.n }; fmt.Println(f()) })
	guard("struct", func() { fmt.Println(node{next: e.next, n: 1 / zero}) })
	guard("array eq", func() { fmt.Println([2]int{s[five], 1} == [2]int{1 / zero, 2}) })
	guard("string cat", func() { fmt.Println(fmt.Sprint(s[five]) + string("abc"[1/zero])) })
	guard("shift", func() { fmt.Println(s[five]<<-(1-zero), 1<<e.n) })
	guard("conv", func() { fmt.Println([2]int(s[five:]), 1/zero) })
	guard("assert", func() { fmt.Println(i.(string), 1/zero) })
	guard("assert2", func() { fmt.Println(1/zero, i.(string)) })
	guard("assert ptr", func() { fmt.Println(i.(*node), 1/zero) })
	guard("assert ptr2", func() { fmt.Println(s[five], i.(*node)) })
	guard("make", func() { fmt.Println(make([]int, e.n), 1/zero) })
	guard("make2", func() { fmt.Println(1/zero, make([]int, zero-1)) })
	guard("min", func() { fmt.Println(1/zero, min(e.n, five)) })
	guard("and panic", func() { fmt.Println(1/zero, zero == 0 && e.n == 1) })
	guard("float map", func() { fmt.Println(map[float64]int{float64(e.n): 1 / zero}) })
	guard("neg", func() { fmt.Println(-(1/zero)+e.n, ^s[five]) })
	guard("closure call", func() { func(a, b int) {}(s[five], e.n) })
}
