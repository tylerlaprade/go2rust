package main

import (
	"bytes"
	"errors"
	"fmt"
	"runtime"
	"strings"
	"sync"
)

type box struct {
	value int
	next  *box
}

func (b *box) load() int { return b.value * 2 }

func between() string { return "between" }

func (b *box) store(v int) {
	b.value += v
}

func (b box) read() int { return b.value }

func (b *box) clone() *box  { return &box{value: b.value + 100} }
func (b *box) into() string { return "into" }
func (b *box) try_into() string {
	return "try_into"
}
func (b *box) raw() string        { return "raw" }
func (b *box) cast(n int) int     { return n + b.value }
func (b *box) base() int          { return -b.value }
func (b *box) is_nil() bool       { return b == nil }
func (b *box) whole() box         { return *b }
func (b *box) with(n int) *box    { b.value = n; return b }
func (b *box) load_() string      { return "load_" }
func (b *box) match() string      { return "match" }
func (b *box) self() *box         { return b }
func (b *box) new() string        { return "new" }
func (b *box) nil() string        { return "nil" }
func (b *box) go_type() string    { return "go_type" }
func (b *box) eq(o *box) bool     { return b.value == o.value }
func (b *box) field(s string) int { return len(s) }

func (b *box) itself() int { return 7 }

func (b *box) under(n int) int { return b.value - n }
func (b *box) to_arg() string  { return "to_arg" }

type clashing interface {
	is(int) bool
	to(string) string
	get() int
	method() string
	receiver() string
	assert() bool
	clone() clashing
	into() string
	val() int
	dynamic() string
	load() int
	is_nil() bool
	under() string
	to_arg() string
}

type clasher struct{ n int }

func (c *clasher) is(n int) bool      { return c.n == n }
func (c *clasher) to(s string) string { return s + "!" }
func (c *clasher) get() int           { return c.n }
func (c *clasher) method() string     { return "method" }
func (c *clasher) receiver() string   { return "receiver" }
func (c *clasher) assert() bool       { return true }
func (c *clasher) clone() clashing    { return &clasher{c.n + 1} }
func (c *clasher) into() string       { return "into" }
func (c *clasher) val() int           { return c.n }
func (c *clasher) dynamic() string    { return "dynamic" }
func (c *clasher) load() int          { return c.n * 3 }
func (c *clasher) is_nil() bool       { return c == nil }
func (c *clasher) under() string      { return "under" }
func (c *clasher) to_arg() string     { return "to_arg" }

type clashingValue int

func (c clashingValue) load() int            { return int(c) }
func (c clashingValue) clone() clashingValue { return c + 1 }
func (c clashingValue) into() string         { return "value into" }
func (c clashingValue) under() string        { return "value under" }
func (c clashingValue) to_arg() int          { return int(c) + 2 }
func (c *clashingValue) store(n int)         { *c = clashingValue(n) }

type pairMethods struct{}

type pair[A, B comparable] struct {
	first  A
	second B
}

func (p *pair[A, B]) set(a A, b B) { p.first, p.second = a, b }
func (p *pair[X, Y]) swap() pair[Y, X] {
	return pair[Y, X]{p.second, p.first}
}
func (p *pair[A, _]) key() A        { return p.first }
func (p pair[A, B]) values() (A, B) { return p.first, p.second }
func (p *pair[A, B]) has(a A) bool  { return p.first == a }

type stack []int

func (s *stack) push(n ...int) { *s = append(*s, n...) }
func (s *stack) pop() int {
	last := (*s)[len(*s)-1]
	*s = (*s)[:len(*s)-1]
	return last
}
func (s stack) len() int { return len(s) }

type grid [4]int

func (g *grid) at(i int) int { return g[i] * 10 }

type table map[string]int

func (t *table) update(k string) int { (*t)[k]++; return (*t)[k] }

type toBox = *box

func (b toBox) aliased() int { return b.value }

func (*box) unnamed() string { return "unnamed" }
func (_ *box) blank(_ int, _ string) string {
	return "blank"
}

func (b *box) last() *box {
	for b.next != nil {
		b = b.next
	}
	return b
}

func (b *box) through() func() int {
	b.value++
	add := func() int {
		b.value++
		return b.load()
	}
	b = &box{value: 1000}
	return add
}

func (b *box) address() bool {
	p := &b
	*p = &box{value: 5}
	return b.value == 5 && (*p).load() == 10
}

func (b *box) shadowed() int {
	{
		b := &box{value: 9}
		b.store(1)
		if b := b.clone(); b != nil {
			return b.value
		}
	}
	return 0
}

func (b *box) each(yield func(int, *box) bool) {
	i := 0
	for ; b != nil; b = b.next {
		if !yield(i, b) {
			return
		}
		i++
	}
}

type embedsPointer struct {
	*box
	name string
}

type embedsValue struct {
	box
	sync.Mutex
	strings.Builder
}

type deep struct{ *embedsValue }

type embedsInterface struct{ clashing }

type loader interface{ load() int }

type buffered struct{ *bytes.Buffer }

func (b *box) cleanup(what string) {
	if r := recover(); r != nil {
		fmt.Println(what, "recovered", r, b.value)
		b.value = -1
	}
}

func (b *box) fails() (err error) {
	defer b.cleanup("fails")
	defer func() { err = errors.New("set late") }()
	var missing *box
	return errors.New(fmt.Sprint(missing.next.value))
}

func (b *box) where() string {
	pc, _, line, _ := runtime.Caller(0)
	return fmt.Sprint(runtime.FuncForPC(pc).Name(), " ", line)
}

func (b box) whereValue() string {
	return func() string {
		pc, _, _, _ := runtime.Caller(0)
		return runtime.FuncForPC(pc).Name()
	}()
}

func (p *pair[A, B]) where() string {
	pc, _, _, _ := runtime.Caller(0)
	return runtime.FuncForPC(pc).Name()
}

func made(n int) *box { fmt.Println("made", n); return &box{value: n} }

func argument(n int) int { fmt.Println("argument", n); return n }

func nilReceiver(what string, f func()) {
	defer func() { fmt.Println(what, recover()) }()
	f()
}

func main() {
	b := &box{value: 3}
	copied := *b
	b.store(4)
	*b = box{value: b.value + 1}
	fmt.Println(b.load(), b.read(), copied.load(), copied.value, between())
	fmt.Println(b.clone().value, b.into(), b.try_into(), b.raw(), b.cast(1), b.base(), b.is_nil(), b.whole().value)
	fmt.Println(b.with(11).load(), b.load_(), b.match(), b.self() == b, b.new(), b.nil(), b.go_type(), b.eq(&box{value: 11}), b.field("four"), b.itself(), b.under(1), b.to_arg())
	fmt.Println(b.aliased(), b.unnamed(), b.blank(1, ""), (*box)(nil).is_nil(), (*box).load(b), box.read(*b))

	var c clashing = &clasher{5}
	fmt.Println(c.is(5), c.to("to"), c.get(), c.method(), c.receiver(), c.assert(), c.clone().get(), c.into(), c.val(), c.dynamic(), c.load(), c.is_nil(), c == nil, c.under(), c.to_arg())
	if same, ok := c.(*clasher); ok && same == c {
		fmt.Println("asserted", same.is(5), clashing.load(c), (*clasher).load(same))
	}

	v := clashingValue(8)
	v.store(9)
	fmt.Println(v.load(), v.clone(), v.into(), v, v.under(), v.to_arg())

	p := &pair[string, int]{}
	p.set("one", 1)
	swapped := p.swap()
	k, w := swapped.values()
	fmt.Println(p.key(), p.has("one"), p.has("two"), k, w, swapped.key(), pairMethods{})

	var s stack
	s.push(1, 2, 3)
	s.push()
	fmt.Println(s.pop(), s.len(), len(s), s)
	g := grid{1, 2, 3, 4}
	fmt.Println(g.at(2), g[2], (&grid{9}).at(0))
	t := table{}
	t.update("a")
	fmt.Println(t.update("a"), t)

	chain := &box{value: 1, next: &box{value: 2, next: &box{value: 3}}}
	fmt.Println(chain.last().load(), chain.value)
	for i, each := range chain.each {
		if i == 2 {
			break
		}
		fmt.Println(i, each.load())
	}
	add := chain.through()
	fmt.Println(add(), add(), chain.value, chain.address(), chain.shadowed())

	ep := embedsPointer{chain, "ep"}
	ev := &embedsValue{box: box{value: 20}}
	ev.store(1)
	ev.Lock()
	ev.WriteString("built")
	ev.Unlock()
	d := deep{ev}
	d.box.store(2)
	d.WriteByte('!')
	fmt.Println(ep.load(), ev.load(), d.load(), d.String(), d.read(), d.Len())
	ei := embedsInterface{c}
	fmt.Println(ei.get(), ei.clone().get(), ei.is_nil())
	for _, l := range []loader{b, ep, &ep, ev, d, &d, ei, v, &v, &embedsPointer{b, ""}} {
		fmt.Print(l.load(), " ")
	}
	fmt.Println()
	unnamed := struct {
		*box
		*strings.Builder
	}{b, &strings.Builder{}}
	unnamed.WriteString("unnamed")
	fmt.Println(unnamed.load(), unnamed.Len(), loader(unnamed).load())
	type local struct{ *box }
	fmt.Println(local{b}.load(), loader(local{b}).load())
	type boxMethods struct{ *box }
	fmt.Println(boxMethods{b}.load(), loader(boxMethods{b}).load())
	buf := buffered{bytes.NewBufferString("text")}
	buf.WriteString(" more")
	fmt.Fprintf(buf, " %d", 1)
	fmt.Println(buf, buf.Len())

	load, store := b.load, b.store
	store(1)
	fmt.Println(load(), b.value == 12)
	read := b.read
	b.store(100)
	fmt.Println(read(), b.read())
	func() {
		defer b.store(1000)
		defer fmt.Println("deferred", b.load())
		b.store(1)
	}()
	var wait sync.WaitGroup
	wait.Add(1)
	go func() { defer wait.Done(); b.store(1) }()
	wait.Wait()
	fmt.Println(b.value)

	fmt.Println(made(1).cast(argument(2)))
	if (&box{value: 1}).load() == 2 && (box{value: 3}).read() == 3 {
		fmt.Println("literals")
	}
	switch (&box{value: 4}).load() {
	case 8:
		fmt.Println("switched")
	}
	fmt.Println(b.fails(), b.value)
	fmt.Println(b.where(), b.whereValue(), p.where())
	fmt.Println(other(b), b.elsewhere(), b.load2())

	var none *box
	var nothing clashing
	nilReceiver("pointer", func() { none.load() })
	nilReceiver("value", func() { none.read() })
	nilReceiver("interface", func() { nothing.load() })
	nilReceiver("method value", func() { _ = nothing.load })
	nilReceiver("bound value", func() { _ = none.read })
	nilReceiver("embedded", func() { embedsPointer{}.load() })
}
