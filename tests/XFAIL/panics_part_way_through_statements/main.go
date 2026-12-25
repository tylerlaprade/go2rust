package main

import "fmt"

type node struct {
	next *node
	n    int
	arr  [2]int
	in   struct{ a, b int }
	m    map[string]int
	s    []int
}

func say(s string, n int) int {
	fmt.Println("ran", s)
	return n
}

func key(s string) string {
	fmt.Println("key", s)
	return s
}

func try(name string, f func()) {
	defer func() { fmt.Println(name, "->", recover()) }()
	f()
}

func half(d int) (a int, err error) {
	defer func() {
		if r := recover(); r != nil {
			fmt.Println("half", a, err, r)
		}
	}()
	a = 1
	return 2, fmt.Errorf("never %d", 1/d)
}

func halfIndex(s []int, i int) (a, b int) {
	defer func() {
		recover()
		fmt.Println("half index", a, b)
	}()
	a, b = 1, 2
	return 7, s[i]
}

func main() {
	var p *node
	q := &node{s: []int{1, 2}}
	zero, five := 0, 5
	s := []int{1, 2, 3}
	arr := [3]int{1, 2, 3}
	var m map[string]int

	try("element store", func() { s[five] = say("value", 1) })
	try("element op", func() { s[five] += say("value", 1) })
	try("element field", func() { []node{{}}[five].n = say("value", 1) })
	try("array element", func() { q.arr[five] = say("value", 1) })
	try("nil field store", func() { p.n = say("value", 1) })
	try("nil inner field store", func() { p.in.b = say("value", 1) })
	try("nil next store", func() { q.next.n = say("value", 1) })
	try("nil next inner store", func() { q.next.in.a = say("value", 1) / zero })
	try("nil store, bad index", func() { p.n = s[five] })
	try("nil next store, bad index", func() { q.next.n = s[five] })
	try("nil next inner, bad index", func() { q.next.in.b = s[five] })
	try("nil next, bad division", func() { q.next.n = five / zero })
	try("bad index, bad division", func() { s[five] = five / zero })
	try("bad index of nil slice field", func() { p.s[five] = five / zero })
	try("bad array index, bad division", func() { q.arr[five] = five / zero })
	try("bad element field, bad division", func() { []node{{}}[five].n = five / zero })
	try("nil map store", func() { m[key("k")] = say("value", 1) })
	try("nil map field", func() { q.m[key("k")] = say("value", 1) })
	try("nil map op", func() { q.m[key("k")] += say("value", 1) })
	try("append, bad element", func() { q.s = append(q.s, say("first", 1), s[five], say("last", 2)) })
	fmt.Println(q.s)
	try("pair, bad second store", func() { q.n, s[five] = 9, 1 })
	fmt.Println(q.n)
	try("pair, bad second value", func() { q.n, s[0] = 10, five/zero })
	fmt.Println(q.n, s)
	try("pair, nil second store", func() { arr[1], p.n = 20, 1 })
	fmt.Println(arr)
	try("arguments", func() { fmt.Println(say("first", 1), s[five], say("last", 2)) })
	try("literal", func() { _ = []int{say("first", 1), five / zero, say("last", 2)} })
	half(zero)
	halfIndex(s, five)
	fmt.Println(s, q.n, q.s)
}
