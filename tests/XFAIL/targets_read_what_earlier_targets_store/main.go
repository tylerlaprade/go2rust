package main

import "fmt"

type node struct {
	n    int
	next *node
}

type table struct {
	at   int
	to   int
	p    *node
	list []int
	row  [3]int
	in   struct{ at, to int }
}

func arrayIndexes() {
	a := [2]int{1, 0}
	a[0], a[a[0]] = 0, 5
	fmt.Println(a)

	b := [3]int{2, 1, 0}
	b[0], b[1], b[b[0]], b[b[1]] = 1, 2, 7, 8
	fmt.Println(b)

	i, c := 0, [3]int{1, 2, 0}
	c[i], c[c[i]] = 2, 9
	fmt.Println(c)

	d, s := [2]int{1, 0}, []int{0, 0}
	d[0], s[d[0]] = 0, 5
	fmt.Println(d, s)

	e, m := [2]int{1, 0}, map[int]int{}
	e[0], m[e[0]] = 0, 5
	fmt.Println(e, m)

	f := [2][2]int{{1, 0}, {0, 0}}
	f[0][0], f[1][f[0][0]] = 0, 5
	fmt.Println(f)

	g := [2][2]int{{1, 0}, {0, 0}}
	g[0], g[1][g[0][0]] = [2]int{}, 5
	fmt.Println(g)

	h := [2]int{1, 0}
	h, h[h[0]] = [2]int{0, 4}, 5
	fmt.Println(h)

	j := [3]int{1, 0, 0}
	j[0], j[j[0]+1] = 0, 5
	fmt.Println(j)
}

func sharedArrays() {
	a := [2]int{1, 0}
	p := &a
	p[0], p[p[0]] = 0, 5
	a[0], a[1-a[0]] = 1, 6
	fmt.Println(a)

	b := [2]int{1, 0}
	show := func() { fmt.Println(b) }
	b[0], b[b[0]] = 0, 5
	show()
}

var global = [2]int{1, 0}

func structFields() {
	t := table{at: 1, to: 2}
	t.at, t.row[t.at] = 0, 5
	fmt.Println(t.at, t.row)

	t.in.at, t.row[t.in.at] = 2, 6
	fmt.Println(t.in.at, t.row)

	t.in, t.row[t.in.at] = struct{ at, to int }{1, 1}, 7
	fmt.Println(t.in, t.row)

	x, y := &node{n: 1}, &node{n: 2}
	t.p = x
	t.p, t.p.n = y, 50
	fmt.Println(x.n, y.n, t.p.n)

	x.next, t.p = y, x
	t.p, t.p.next, t.p.n = t.p.next, nil, 60
	fmt.Println(x.n, x.next == nil, y.n, t.p.n)

	t.p = x
	t.p, *t.p = y, node{n: 70}
	fmt.Println(x.n, y.n)

	one, two := []int{0}, []int{0}
	t.list = one
	t.list, t.list[0] = two, 8
	fmt.Println(one, two)

	u := [2]table{{at: 1}, {at: 0}}
	u[0].at, u[u[0].at].to = 0, 9
	fmt.Println(u[0].to, u[1].to)

	u[1].p = x
	u[1].p, u[1].p.n = y, 80
	fmt.Println(x.n, y.n)

	i := 1
	u[i].p = x
	u[i].p, u[1].p.n = y, 81
	fmt.Println(x.n, y.n)
}

func two() (int, int) { return 0, 5 }

func oneResult(c chan int, m map[int]int, v any) {
	a := [2]int{1, 0}
	a[0], a[a[0]] = two()
	fmt.Println(a)

	t := table{at: 1}
	ok := [2]bool{}
	t.at, ok[t.at] = m[3]
	fmt.Println(t.at, ok)

	t.at, ok = 1, [2]bool{}
	t.at, ok[t.at] = <-c
	fmt.Println(t.at, ok)

	t.at, ok = 1, [2]bool{}
	t.at, ok[t.at] = v.(int)
	fmt.Println(t.at, ok)

	t.at, ok = 1, [2]bool{}
	select {
	case t.at, ok[t.at] = <-c:
	}
	fmt.Println(t.at, ok)
}

func pairs(yield func(int, int) bool) {
	_ = yield(0, 5) && yield(1, 6)
}

func ranges() {
	a := [2]int{1, 0}
	for a[0], a[a[0]] = range []int{5} {
	}
	fmt.Println(a)

	t := table{at: 1}
	for t.at, t.row[t.at] = range []int{5, 6, 7} {
	}
	fmt.Println(t.at, t.row)

	b := [2]int{1, 0}
	for b[0], b[b[0]] = range pairs {
		fmt.Println(b)
	}

	c := [3]int{1, 0, 0}
	for c[c[0]] = range 3 {
		fmt.Println(c)
	}
}

func updates() {
	a := [3]int{1, 5, 9}
	a[a[0]]++
	a[a[0]] += a[0]
	a[a[0]] <<= a[0]
	a[a[0]] /= a[0]
	a[a[0]] &^= a[0]
	fmt.Println(a)
	b := [3]int{0, 5, 9}
	b[b[0]]++
	b[b[0]] += 1
	b[b[0]] -= b[1]
	fmt.Println(b)
	c := [2]int{0, 7}
	c[c[0]] = c[1] - 6
	c[c[0]] = c[0]
	fmt.Println(c)
	t := table{at: 1}
	t.row[t.at]++
	t.row[t.at], t.at = t.at, t.row[t.at]+1
	fmt.Println(t.at, t.row)
}

func swapped(a [2]int, t table) (int, [2]int, int) {
	a[0], a[1] = a[1], a[0]
	t.at, t.to = t.to, t.at
	return t.at, a, t.to
}

func named(change int) (a [2]int, i int, t table) {
	defer func() { a[0] += change }()
	a, i, t.at = [2]int{1, 2}, 1, 1
	return [2]int{7, 8}, a[i], table{at: a[0], to: t.at}
}

func plainNamed() (a [2]int, i int, t table) {
	a, i, t.at = [2]int{1, 2}, 1, 1
	return [2]int{7, 8}, a[i], table{at: a[0], to: t.at}
}

func arguments() {
	a := [2]int{1, 0}
	set := func(v int) int { a[0] = v; return v }
	fmt.Println(a[0], set(3), a[0], a)
	t := table{at: 1}
	move := func() int { t.at = 2; return 9 }
	t.row[t.at] = move()
	fmt.Println(t.row)
	t.at = 1
	t.row[t.at], t.to = move(), t.at
	fmt.Println(t.row, t.to)
}

func panics() {
	a := [2]int{5, 0}
	defer func() { fmt.Println(recover(), a) }()
	a[1], a[a[0]] = 4, 5
}

func panicsAfterAStore() {
	a := [2]int{1, 0}
	i := 0
	defer func() { fmt.Println(recover(), a) }()
	a[i], a[a[i]+4] = 0, 5
}

type inner struct{ at int }

type outer struct {
	inner
	name string
	deep [2]struct{ row [2]int }
}

func aliases() {
	a := [2]int{1, 0}
	p := &a
	p[0], a[a[0]] = 0, 5
	fmt.Println(a)

	a = [2]int{1, 0}
	s := a[:]
	s[0], a[a[0]] = 0, 5
	fmt.Println(a)

	a = [2]int{1, 0}
	a[0], s[a[0]] = 0, 5
	fmt.Println(a)

	t := table{at: 1}
	q := &t
	q.at, t.row[t.at] = 0, 5
	t.at, q.row[t.at] = 2, 6
	fmt.Println(t.at, t.row)

	i := 1
	r := &i
	*r, t.row[i] = 2, 7
	i, t.row[*r] = 0, 8
	fmt.Println(i, t.row)

	b := [2]int{1, 0}
	at := &b[0]
	*at, b[b[0]] = 0, 5
	fmt.Println(b)
}

func nested() {
	a, b, c := [2]int{1, 0}, [2]int{0, 1}, [2]int{}
	a[0], c[b[a[0]]] = 0, 5
	fmt.Println(a, c)

	o := outer{inner: inner{1}, name: "ab"}
	o.at, c[o.inner.at] = 0, 6
	fmt.Println(o.at, c)
	o.inner, c[1-o.at] = inner{1}, 7
	fmt.Println(o.at, c)

	m := map[byte]int{}
	o.name, m[o.name[0]] = "cd", 1
	fmt.Println(m)

	o.deep[0].row[0] = 1
	o.deep[0].row[0], o.deep[1].row[o.deep[0].row[0]] = 0, 9
	fmt.Println(o.deep)

	i, j := 0, 1
	o.deep[i].row[j], o.deep[j].row[o.deep[0].row[1]] = 1, 3
	(o.deep[i]).row[1], (o.deep[j]).row[(o.deep[0].row[1])] = 0, 4
	fmt.Println(o.deep)

	x, y := 1, 2
	to := [2]*int{&x, &y}
	a = [2]int{1, 0}
	a[0], *to[a[0]] = 0, 9
	fmt.Println(x, y)
	to[0], *to[0] = &y, 8
	fmt.Println(x, y)

	f := [2]bool{true, false}
	k := map[bool]int{}
	f[0], k[f[0] && !f[1]] = false, 1
	fmt.Println(k)

	w := [2]struct{ n [2]int }{{[2]int{1, 0}}, {}}
	v := map[[2]int]int{}
	w[0].n[0], v[w[0].n] = 0, 1
	fmt.Println(v)

	n := [2]int{1, 0}
	var held any = 1
	z := map[any]int{}
	n[0], z[n[0]] = 0, 5
	fmt.Println(z[held])
}

func anyArray[A [2]int | [3]int](a A) ([]int, A) {
	s := []int{0, 0}
	a[0], s[a[0]] = 0, 5
	h := struct{ in A }{a}
	h.in[0] = 1
	h.in[0], h.in[h.in[0]] = 0, 6
	return s, h.in
}

func anyLength[A [2]int | [3]int](a A) A {
	a[0], a[a[0]] = 0, 5
	return a
}

func main() {
	arrayIndexes()
	sharedArrays()
	global[0], global[global[0]] = 0, 5
	fmt.Println(global)
	structFields()
	c := make(chan int, 2)
	c <- 0
	c <- 0
	oneResult(c, map[int]int{3: 0}, 0)
	ranges()
	updates()
	fmt.Println(swapped([2]int{1, 2}, table{at: 3, to: 4}))
	fmt.Println(named(10))
	fmt.Println(plainNamed())
	arguments()
	aliases()
	nested()
	fmt.Println(anyArray([3]int{1, 0, 0}))
	panics()
	panicsAfterAStore()
	fmt.Println(anyLength([2]int{1, 0}), anyLength([3]int{1, 0, 0}))
}
