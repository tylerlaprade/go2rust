package main

import (
	"errors"
	"fmt"
	"runtime"
	"strings"
)

type point struct {
	x, y int
	name string
	arr  [4]int
}

func (p *point) set(v int) { p.x = v; p.arr[1] = v }
func (p *point) sum() (s int) {
	for i, v := range &p.arr {
		s += i * v
	}
	return s + p.x
}
func (p point) copied() int { return p.x + p.y }
func (p *point) later()     { defer p.set(7); defer func() { p.y++ }(); func() { p.x++ }() }
func (p *point) chain(n int) {
	if n > 0 {
		p.x++
		p.chain(n - 1)
	}
}

type outer struct {
	point
	b strings.Builder
}

func bump(p *int) int        { *p++; return *p }
func swap(a, b *int)         { *a, *b = *b, *a }
func pair(p *int, v int) int { *p += v; return *p * 10 }
func fill(m *map[string]int) {
	if *m == nil {
		*m = map[string]int{}
	}
	(*m)["k"]++
}
func grow(s *[]int, v int) { *s = append(*s, v) }

func builders() string {
	var b strings.Builder
	for i := range 5 {
		b.WriteByte(byte('a' + i))
		b.WriteString("-")
	}
	fmt.Fprintf(&b, "%d", b.Len())
	return b.String()
}

func onStack(n int) string {
	var b strings.Builder
	for i := range n {
		b.WriteByte(byte('a' + i%26))
	}
	return b.String()
}

func named(v int) (p point, err error) {
	p.set(v)
	if v > 3 {
		err = errors.New("big")
		return
	}
	bump(&p.y)
	return p, nil
}

func recovers(v int) (out string) {
	defer func() {
		if r := recover(); r != nil {
			out = fmt.Sprint("recovered ", r)
		}
	}()
	var p point
	p.set(v)
	deep(&p, 4)
	return fmt.Sprint(p.x)
}

func deep(p *point, n int) {
	var mine point
	mine.set(n)
	if n == 0 {
		panic(fmt.Sprint("deep ", p.x, mine.x))
	}
	p.x += mine.sum()
	deep(p, n-1)
}

func landsAndGoesOn() int {
	var total point
	for i := range 3 {
		func() {
			defer func() { recover() }()
			var local point
			local.set(i)
			deep(&local, i)
		}()
		total.set(total.x + i + 1)
	}
	return total.sum()
}

func inits(v int) int {
	if q := (point{x: v}); q.sum() > 3 {
		q.set(4)
		return q.sum()
	} else if r := (point{y: v}); bump(&r.y) > 2 {
		return r.y
	}
	switch s := v * 2; bump(&s) {
	case 3:
		return s
	default:
		return -s
	}
}

func generic[T any](v T, use func(*T)) T {
	p := v
	q := v
	same(&p)
	same(&q)
	use(&q)
	return p
}
func same[T any](p *T) *T { return nil }

func copiedBuilder() (r any) {
	defer func() { r = recover() }()
	made := func() strings.Builder { var b strings.Builder; b.WriteString("x"); return b }
	b := made()
	b.WriteString("y")
	return b.String()
}

func order() string {
	a := 1
	return fmt.Sprint(a, bump(&a), a, pair(&a, a), a, a+bump(&a)*a)
}

func main() {
	var p point
	p.set(3)
	bump(&p.x)
	bump(&p.arr[2])
	swap(&p.x, &p.y)
	swap(&p.x, &p.x)
	p.later()
	p.chain(5)
	fmt.Println(p, p.sum(), p.copied())
	var m map[string]int
	fill(&m)
	fill(&m)
	var s []int
	for i := range 6 {
		grow(&s, i)
	}
	fmt.Println(m, s, builders(), onStack(40))
	fmt.Println(named(2))
	fmt.Println(named(5))
	fmt.Println(recovers(3), landsAndGoesOn())
	fmt.Println(inits(0), inits(1), inits(2), inits(3), inits(9))
	var o outer
	o.set(8)
	o.b.WriteString("embedded")
	fmt.Println(o.sum(), o.b.String(), o.copied())
	fmt.Println(generic("v", func(s *string) { *s += "!" }))
	fmt.Println(copiedBuilder())
	fmt.Println(order())
	for i := 0; i < 5; i++ {
		bump(&i)
		fmt.Print(i, " ")
	}
	fmt.Println()
	fs := []func() int{}
	for i := range 3 {
		n := i
		bump(&n)
		fs = append(fs, func() int { return n })
		bump(&n)
	}
	for _, f := range fs {
		fmt.Print(f(), " ")
	}
	fmt.Println()
	keptPointers()
	collected()
}

type holder struct {
	p    *int
	next *holder
}

type keeper interface{ take(p *int) }

func (h *holder) take(p *int) { h.p = p }

var kept *int

func keep(p *int)                 { kept = p }
func through(p *int)              { keep(p) }
func same2(p *int) *int           { return p }
func into(h *holder, p *int)      { *h = holder{p: p} }
func send(c chan<- *int, p *int)  { c <- p }
func literal(p *int) func() int   { return func() int { *p++; return *p } }
func asAny(p *int) any            { return p }
func named2(p *int) (r *int)      { r = p; return }
func slice(a *[3]int) []int       { return a[1:] }
func field(p *point) *int         { return &p.arr[2] }
func later(p *int, done chan int) { go func() { *p *= 2; done <- *p }() }

func (h *holder) link(n *holder) *holder { h.next = n; return h }

func overwrite(n int) int {
	var room point
	room.set(n)
	if n == 0 {
		return room.sum()
	}
	return overwrite(n-1) + room.x
}

func global(v int)            { through(&v) }
func returned(v int) *int     { w := v; return same2(&w) }
func stored(v int) holder     { var h holder; w := v; into(&h, &w); return h }
func sent(v int) *int         { c := make(chan *int, 1); w := v; send(c, &w); return <-c }
func closed(v int) func() int { w := v; return literal(&w) }
func boxed(v int) any         { w := v; return asAny(&w) }
func result(v int) *int       { w := v; return named2(&w) }
func sliced(v int) []int      { a := [3]int{v, v + 1, v + 2}; return slice(&a) }
func fielded(v int) *int      { var p point; p.arr[2] = v; return field(&p) }
func dynamic(v int) keeper    { var k keeper = &holder{}; w := v; k.take(&w); return k }
func value(v int) *int        { f := same2; w := v; return f(&w) }
func method(v int) func(int)  { var p point; p.x = v; shown = &p; return p.set }
func linked(v int) *holder    { w := v; var a, b holder; b.p = &w; return a.link(&b) }
func inLoop() (all []*int) {
	for i := range 3 {
		w := i * 10
		all = append(all, same2(&w))
	}
	return
}
func ranThen(v int) (int, *int) { done := make(chan int); w := v; later(&w, done); return <-done, &w }

var shown *point

func keptPointers() {
	global(11)
	a, b, c, d, e, f := returned(12), stored(13), sent(14), closed(15), boxed(16), result(17)
	g, h, i, j, k, l := sliced(18), fielded(19), dynamic(20), value(21), linked(22), inLoop()
	m := method(23)
	n, o := ranThen(24)
	overwrite(40)
	fmt.Println(*kept, *a, *b.p, *c, d(), d(), *e.(*int), *f)
	fmt.Println(g, *h, *i.(*holder).p, *j, *k.next.p, *l[0], *l[1], *l[2])
	m(shown.x + 1)
	fmt.Println(shown.x, n, *o)
}

type list struct {
	first *holder
	n     int
}

func (l *list) push(v int) {
	w := v
	l.first = &holder{p: &w, next: l.first}
	l.n++
}

func (l *list) total() (t int) {
	for h := l.first; h != nil; h = h.next {
		t += *h.p
	}
	return
}

func collected() {
	done := make(chan int)
	for g := range 3 {
		go func() {
			var l list
			for i := range 2000 {
				l.push(i * (g + 1))
				if i%500 == 0 {
					runtime.GC()
				}
				func() {
					defer func() { recover() }()
					var dropped list
					dropped.push(i)
					deep(&point{x: i}, 1)
				}()
			}
			runtime.GC()
			done <- l.total()
		}()
	}
	fmt.Println(<-done + <-done + <-done)
}
