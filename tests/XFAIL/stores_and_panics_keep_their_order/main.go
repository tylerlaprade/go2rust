package main

import (
	"errors"
	"fmt"
	"os"
	"strings"
)

type node struct {
	n    int
	s    []int
	arr  [3]int
	grid [3][3]int
	next *node
	m    map[string]int
	f    func(int) int
}

type big struct {
	a [40]int
	n int
}

func (b big) val(xs ...any) int { return b.n*100 + len(xs) }
func (b *big) ptr(x int) int    { return b.n*100 + x }
func (n node) val(x int) int    { return n.n*100 + x }
func (n *node) up() int         { n.n++; return n.n }
func (n *node) push(x int) []int {
	n.s = append(n.s, x)
	return n.s
}

type pair struct{ a, b any }

var base = 2

func bump() int { base++; return base }

var (
	arr0             = [2]int{base, bump()}
	st0              = struct{ a, b int }{base, bump()}
	ptr0             = &node{n: base, arr: [3]int{bump(), base}}
	nest0            = [][]int{{base, bump()}, {base * 10, bump()}}
	any0       any   = []int{base, bump()}
	any1             = any([2]int{base, bump()})
	mapIn0           = []map[int]int{{base: bump()}, {base: bump()}}
	ptrs0            = []*node{{n: base}, {n: bump()}, {n: base}}
	pairs            = []pair{{base, bump()}, {b: base, a: bump()}}
	call0            = fmt.Sprint(base, bump())
	callLit          = fmt.Sprint([]int{base, bump()}, base)
	x0, y0           = base, bump()
	z0, w0     any   = base, bump()
	e0         error = errors.New(fmt.Sprint(base, bump(), base))
	fn0              = func() []int { v := bump(); return []int{base, v} }()
	short0           = base > 0 && base*10+bump() == 0
	swap0            = strings.Repeat("a", bump()-base) + fmt.Sprint(base)
	_                = bump()
	afterBlank       = base
)

func guard(name string, f func()) {
	defer func() {
		if r := recover(); r != nil {
			fmt.Println(name, "panic:", r)
		} else {
			fmt.Println(name, "ok")
		}
	}()
	f()
}

type number interface{ ~int | ~float64 }

func sum[T number](p *T, f func() T) T { return *p + f() }

func pick[T any](s []T, i int, f func() int) (T, int) { return s[i], f() }

func show[T any](p *T, f func() T) string { return fmt.Sprint(*p, f()) }

func at[S ~[]E, E any](s S, i int, g func() S) (E, S) { return s[i], g() }

func results(p *node) (a, b int, c []int) {
	defer func() { fmt.Println("results", a, b, c) }()
	a = 7
	return p.up(), a + p.n, p.push(a)
}

func resultsPanic(p *node, zero int) (a, b int) {
	defer func() { recover(); fmt.Println("resultsPanic", a, b) }()
	a, b = 7, 8
	return p.n, 1 / zero
}

func main() {
	fmt.Println(arr0, st0, ptr0.n, ptr0.arr, nest0, any0, any1, mapIn0)
	fmt.Println(ptrs0[0].n, ptrs0[1].n, ptrs0[2].n, pairs, call0, callLit, x0, y0, z0, w0, e0, fn0, short0, swap0, afterBlank)

	s, five, one, zero := []int{1, 2, 3}, 5, 1, 0
	var i any = 1
	var np *node
	var nb *big
	p := &node{n: 1, s: []int{1, 2, 3, 4, 5, 6, 7, 8}, arr: [3]int{1, 2, 3}, m: map[string]int{"a": 1}}
	b := &big{n: 3}
	lo := 0
	next := func() int { lo++; return lo }
	far := func() int { lo += 3; return lo }

	fmt.Println(p.s[lo:far()], lo)
	fmt.Println(p.s[next():far()], lo)
	lo = 0
	guard("slice3", func() { fmt.Println(p.s[lo:far():far()], lo) })
	lo = 0
	lo = 0
	fmt.Println(p.arr[lo%3], next(), p.arr[lo%3], next(), p.grid[lo%3][(next()+lo)%3])
	lo = 0
	fmt.Println("abcdefgh"[lo:], next(), fmt.Sprint(lo)+fmt.Sprint(next())+fmt.Sprint(lo))
	x, y := lo, next()
	fmt.Println(x, y)
	lo, x = next(), lo
	fmt.Println(lo, x)
	p.n, p.arr[p.n%3] = p.up(), p.up()
	fmt.Println(p.n, p.arr)
	p.s[p.s[0]%8], p.s[1] = p.up(), p.s[p.s[1]%8]
	fmt.Println(p.s)
	p, p.next = &node{n: 50, m: map[string]int{}, arr: [3]int{4, 5, 6}}, p
	fmt.Println(p.n, p.next == nil)
	fmt.Println(p.val(p.up()), (*p).val(p.up()), node{n: p.n}.val(p.up()))
	p.m["k"] += p.n + p.up()
	p.m[fmt.Sprint(p.n)] = p.up()
	fmt.Println(p.m)
	ii := 1
	inc := func() int { ii++; return ii }
	ii += inc()
	fmt.Println(ii)
	ii = ii*10 + inc()
	fmt.Println(ii)
	a := [3]int{1, 2, 3}
	setA := func() int { a[0] = 9; return a[0] }
	fmt.Println(a, setA(), a)
	a[0] = 1
	c := [2][3]int{a, {setA()}}
	fmt.Println(c, a == [3]int{setA(), 2, 3})
	fmt.Println(results(&node{n: 1}))
	fmt.Println(resultsPanic(&node{n: 1}, zero))
	f := 1.5
	fmt.Println(sum(&f, func() float64 { f = 3; return 1 }), show(&ii, func() int { ii = 0; return 1 }))
	fmt.Println(pick(s, 0, func() int { return 0 }))

	guard("println", func() { fmt.Println(s[five], i.(*node)) })
	guard("bool", func() { fmt.Println(s[five], i.(func()) == nil) })
	guard("deref", func() { fmt.Println(s[five], i.(*node).n) })
	guard("pair", func() { a, b := s[five], i.(*node); fmt.Println(a, b) })
	guard("lit", func() { x := []any{s[five], i.(*node)}; fmt.Println(x) })
	guard("defer big idx", func() { defer nb.val(s[five]) })
	guard("defer big div", func() { defer nb.val(one / zero) })
	guard("defer big nil", func() { defer nb.val(np.n, s[five]) })
	guard("defer ptr", func() { defer nb.ptr(s[five]) })
	guard("defer lit", func() { defer fmt.Fprintln(os.Stdout, []int{s[five], one / zero}, np.n) })
	guard("defer lit2", func() { defer show2([2]int{one / zero, s[five]}, np.n) })
	guard("defer lit3", func() { defer show2([2]int{1, 2}, s[five]) })
	guard("defer fn", func() { defer np.f(s[five]) })
	guard("defer fn2", func() { defer p.f(1) })
	guard("defer order", func() { defer show2([2]int{p.n, p.up()}, p.n) })
	guard("defer big order", func() { defer fmt.Println(b.n, b.ptr(p.up()), p.n); b.n = 5 })
	guard("defer arg", func() { defer fmt.Println(p.arr, p.up(), p.arr[0]); p.arr[0] = 77 })
	guard("go big", func() { go nb.val(s[five]) })
	guard("iface eq", func() { fmt.Println(i == s[five], np.n) })
	guard("eq right", func() { fmt.Println(any(np.n) == any(s[five])) })
	guard("eq mixed", func() { fmt.Println(any(np.n) == 1/zero) })
	guard("neq mixed", func() { fmt.Println(s[five] != any(np.n)) })
	guard("eq var", func() { e := p; fmt.Println(e.up() == any(e.n), any(e.n) == any(e.up())) })
	guard("array idx", func() { fmt.Println(np.arr[s[five]]) })
	guard("array grid", func() { fmt.Println(np.grid[s[five]][one/zero]) })
	guard("array grid2", func() { fmt.Println(p.grid[five][one/zero]) })
	guard("array grid3", func() { p.grid[five][one/zero] = np.n })
	guard("array grid4", func() { np.grid[one][s[five]]++ })
	guard("array set", func() { np.arr[s[five]] = p.up() })
	guard("append spread", func() { fmt.Println(append(np.s, s[five:]...)) })
	guard("append elems", func() { fmt.Println(append(np.s, one/zero, s[five])) })
	guard("append get", func() { fmt.Println(append(s[:five], np.n)) })
	guard("fprintln", func() { fmt.Fprintln(os.Stdout, np.n, one/zero) })
	guard("concat", func() { fmt.Println(fmt.Sprint(np == nil) + string(rune(s[five])) + fmt.Sprint(one)) })
	guard("shift", func() { fmt.Println(1<<(zero-one), one/zero) })
	guard("shift2", func() { fmt.Println(one/zero, 1<<(zero-one)) })
	guard("make", func() { fmt.Println(one/zero, make([]int, zero-1)) })
	guard("array conv", func() { fmt.Println(one/zero, [4]int(s)) })
	guard("array conv2", func() { fmt.Println([4]int(s), one/zero) })
	guard("closure par", func() {
		q, r := 1, 2
		h := func() int { q++; return q }
		q, r = r, q+h()
		fmt.Println(q, r)
		q, r = h(), q
		fmt.Println(q, r)
	})
	guard("half store", func() {
		q := &node{n: 1}
		defer func() { fmt.Println(recover(), q.n) }()
		q.n, np.n = 5, 6
	})
	guard("half store2", func() {
		q := []int{1, 2, 3}
		defer func() { fmt.Println(recover(), q) }()
		q[0], q[five] = 5, 6
	})
	guard("half store3", func() {
		q := []int{1, 2, 3}
		defer func() { fmt.Println(recover(), q) }()
		q[0], q[1] = 5, one/zero
	})
	guard("half store map", func() {
		q := map[int]int{}
		var nm map[int]int
		defer func() { fmt.Println(recover(), q) }()
		q[1], nm[1] = 5, 6
	})
	guard("range", func() {
		q := []int{1, 2, 3}
		for q[0], five = range q {
			fmt.Println(q, five)
		}
		five = 5
	})
	guard("switch", func() {
		q := p
		switch q.n {
		case q.up() - 1, q.n:
			fmt.Println("first", q.n)
			fallthrough
		case q.up():
			fmt.Println("second", q.n)
		default:
			fmt.Println("none", q.n)
		}
	outer:
		for {
			switch {
			case q.n > 0 && q.n+1 == q.up():
				fmt.Println("grown", q.n)
				break outer
			}
			fmt.Println("again")
			break
		}
	})
	guard("select", func() {
		c := make(chan int, 4)
		q := p
		select {
		case c <- q.n*10 + q.up():
		default:
		}
		var ok bool
		select {
		case q.arr[q.n%3], ok = <-c:
			fmt.Println(q.arr, ok)
		default:
		}
	})
}

func show2(a [2]int, n int) { fmt.Println("show2", a, n) }
