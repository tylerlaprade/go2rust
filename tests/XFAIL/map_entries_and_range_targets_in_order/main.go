package main

import (
	"fmt"
	"math"
)

type node struct {
	n    int
	next *node
	m    map[int]int
}
type pair struct{ a, b int }

func say(n int) int { fmt.Print(" say", n); return n }

type word string

func (w word) String() string { return "word " + string(w) }

func try(name string, f func()) {
	fmt.Print(name, ":")
	defer func() { fmt.Println(" ->", recover()) }()
	f()
}

var global map[int]int

func main() {
	var p *node
	var none map[int]int
	var s []int
	zero := 0
	x := 0
	show := func(m any) { fmt.Print(" ", m, " x=", x); x = 0 }

	try("deref", func() { m := map[int]int{}; defer show(m); m[1], x = p.n, 9 })
	try("deref after call", func() { m := map[int]int{}; defer show(m); m[1], x = p.n+say(2), 9 })
	try("existing key", func() { m := map[int]int{1: 5}; defer show(m); m[1], x = p.n, 9 })
	try("second", func() { m := map[int]int{}; defer show(m); x, m[1] = 9, p.n })
	try("second reads memory", func() { m := map[int]int{}; defer show(m); m[2], m[1] = 9, p.n })
	try("divide", func() { m := map[int]int{}; defer show(m); m[1], x = 1/zero, 9 })
	try("index", func() { m := map[int]int{}; defer show(m); m[1], x = s[3], 9 })
	try("slice", func() { m := map[int][]int{}; defer show(m); m[1], x = s[3:], 9 })
	try("assert", func() { m := map[int]int{}; var a any; defer show(m); m[1], x = a.(int), 9 })
	try("convert to array", func() { m := map[int][2]int{}; defer show(m); m[1], x = [2]int(s), 9 })
	try("other's value", func() { m := map[int]int{}; defer show(m); m[1], x = 7, p.n })
	try("nil map", func() { none[1], x = p.n, 9 })
	try("nil map then divide", func() { none[1], x = 1/zero, 9 })
	try("nil map in second", func() { x, none[1] = 9, p.n })
	try("nil map's owner", func() { p.m[1], x = 1/zero, 9 })
	try("unhashable", func() { m := map[any]int{}; defer show(m); m[[]int{}], x = p.n, 9 })
	try("len", func() { m := map[int]int{}; defer show(m); m[1], x = len(m), 9 })
	try("len both", func() { m := map[int]int{}; defer show(m); m[1], x = len(m), len(m) })
	try("len second", func() { m := map[int]int{}; defer show(m); x, m[1] = len(m), len(m) })
	try("len in sum", func() { m := map[int]int{4: 4}; defer show(m); m[1], x = len(m)*10+say(1), 9 })
	try("len alone", func() { m := map[int]int{}; defer show(m); m[1] = len(m) })
	try("read back", func() { m := map[int]int{1: 3}; defer show(m); m[1], x = m[1]+1, 9 })
	try("swap", func() { m := map[int]int{1: 3, 2: 4}; defer show(m); m[1], m[2] = m[2], m[1] })
	try("nan", func() {
		m := map[float64]int{}
		func() { defer func() { recover() }(); m[math.NaN()], x = p.n, 9 }()
		fmt.Print(" ", len(m))
		m[math.NaN()], x = len(m), 9
		sum := 0
		for _, v := range m {
			sum += v
		}
		show(sum)
	})
	try("struct value", func() { m := map[int]pair{}; defer show(m); m[1], x = pair{1, p.n}, 9 })
	try("deep", func() { m := map[int]int{}; defer show(m); m[1], x = p.next.n, 9 })
	try("maps of maps", func() { m := map[int]map[int]int{}; defer show(m); m[1][2], x = p.n, 9 })
	try("three", func() { m := map[int]int{}; defer show(m); m[1], m[2], m[3] = 1, p.n, 3 })
	try("three late", func() { m := map[int]int{}; defer show(m); m[1], x, m[3] = 1, 2, p.n })
	try("key and value", func() { m := map[int]int{}; defer show(m); m[p.n], x = 1/zero, 9 })
	try("big value", func() {
		m := map[int][40]int{}
		q := (*[40]int)(nil)
		defer func() { fmt.Print(" ", len(m)) }()
		m[1], x = *q, 9
	})
	try("string", func() { m := map[string]string{}; var t *string; defer show(m); m["a"], x = *t, 9 })
	try("closure", func() {
		m := map[int]func(){}
		defer func() { fmt.Print(" ", len(m)) }()
		var f *func()
		m[1], x = *f, 9
	})
	try("interface", func() { m := map[int]any{}; defer show(m); m[1], x = p.n, 9 })
	try("interface len", func() { m := map[int]any{}; defer show(m); m[1], x = len(m), 9 })
	try("global", func() { global = map[int]int{}; defer show(global); global[1], x = len(global), 9 })
	try("append", func() { m := map[int][]int{}; defer show(m); m[1], x = append(m[1], p.n), 9 })
	try("append len", func() { m := map[int][]int{}; defer show(m); m[1], x = append(m[1], len(m)), 9 })

	var b int
	t := []int{1, 2, 3}
	reset := func() { fmt.Print(" ", b, t); b, t = 0, []int{1, 2, 3} }
	try("range index", func() {
		defer reset()
		for b, t[p.n+say(1)] = range []int{4, 5} {
		}
	})
	try("range map", func() {
		m := map[int]int{}
		defer show(m)
		defer reset()
		for b, m[p.n+say(1)] = range []int{4, 5} {
		}
	})
	try("range key", func() {
		defer reset()
		for t[p.n+say(1)], b = range []int{4, 5} {
		}
	})
	try("range key only", func() {
		defer reset()
		for t[p.n+say(1)] = range []int{4, 5} {
		}
	})
	try("range both", func() {
		defer reset()
		for t[say(0)], t[p.n+say(1)] = range []int{4, 5} {
		}
	})
	try("range empty", func() {
		defer reset()
		for b, t[p.n+say(1)] = range []int{} {
		}
	})
	try("range fine", func() {
		defer reset()
		for b, t[b+say(1)] = range []int{4, 5} {
		}
	})
	try("range chain", func() {
		defer reset()
		for b, p.next.m[say(1)] = range []int{4, 5} {
		}
	})
	try("range over map", func() {
		defer reset()
		for b, t[p.n+say(1)] = range map[int]int{4: 5} {
		}
	})
	try("range over string", func() {
		defer reset()
		var r []rune
		for b, r[p.n+say(1)] = range "ab" {
		}
	})
	try("range over int", func() {
		defer reset()
		for t[p.n+say(1)] = range 3 {
		}
	})
	try("range over func", func() {
		defer reset()
		for b, t[p.n+say(1)] = range func(y func(int, int) bool) { y(4, 5) } {
		}
	})
	try("range over chan", func() {
		defer reset()
		c := make(chan int, 1)
		c <- 4
		for t[p.n+say(1)] = range c {
		}
	})
	try("range len", func() {
		m := map[int]int{}
		defer show(m)
		for b, m[len(m)+say(1)] = range []int{4, 5} {
		}
	})
	try("range over func into its key", func() {
		defer reset()
		for b, t[b] = range func(y func(int, int) bool) { _ = y(1, 5) && y(2, 6) } {
		}
	})
	try("range over func keeps", func() {
		defer reset()
		for t[say(0)], b = range func(y func(int, int) bool) { _ = y(1, 5) && y(2, 6) } {
		}
	})
	try("range over func key", func() {
		defer reset()
		for t[p.n+say(0)] = range func(y func(int) bool) { y(1) } {
		}
	})
	try("range blank key", func() {
		defer reset()
		for _, t[say(1)] = range []int{7, 8} {
		}
	})
	try("range blank value", func() {
		defer reset()
		for t[say(1)], _ = range []int{7, 8} {
		}
	})
	try("range array", func() {
		defer reset()
		for b, t[b] = range [2]int{7, 8} {
		}
	})
	try("range array pointer", func() {
		defer reset()
		for b, t[b] = range &[2]int{7, 8} {
		}
	})
	try("range field", func() {
		defer reset()
		var o node
		for b, o.n = range t {
			t[2] = 40
		}
		fmt.Print(" ", o.n)
	})
	try("range continue", func() {
		defer reset()
		for b, t[b] = range t {
			if b == 0 {
				continue
			}
			break
		}
	})
	try("range to an interface", func() {
		a := []fmt.Stringer{nil, nil, nil}
		for x, a[x] = range []word{"h", "e", "y"} {
		}
		fmt.Print(" ", a)
	})
	try("range uint8", func() {
		a := []uint8{9, 9}
		for a[say(1)] = range uint8(3) {
		}
		fmt.Print(" ", a)
	})
	try("range untyped", func() {
		a := []uint8{9, 9}
		for a[say(1)] = range 3 {
		}
		fmt.Print(" ", a)
	})
	try("range closure", func() {
		defer reset()
		var fs []func() int
		for b, t[1] = range []int{7, 8} {
			fs = append(fs, func() int { return t[1] })
		}
		fmt.Print(" ", fs[0]())
	})
	try("range nil map", func() {
		for b, none[1] = range []int{7} {
		}
	})
	try("range nil map empty", func() {
		for b, none[1] = range []int{} {
		}
	})
	try("range labeled", func() {
		defer reset()
	outer:
		for b, t[b] = range []int{7, 8, 9} {
			for {
				continue outer
			}
		}
	})
	try("split", func() {
		m := map[int]int{}
		defer show(m)
		q := &node{n: 1}
		q.n, m[q.n+say(1)], x = say(5), 1/zero+q.n, q.n
	})
	try("split entry", func() {
		m := map[int]int{}
		defer show(m)
		q := &node{n: 1}
		m[1], q.n, m[2], q.next.n = p.n, 3, q.n, 4
	})
	try("range into its key", func() {
		defer reset()
		for b, t[b] = range []int{7, 8, 9} {
		}
	})
}
