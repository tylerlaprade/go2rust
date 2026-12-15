// Pointers to variables that calls use and do not keep, and pointers
// they keep: a variable a kept pointer points to must outlive its frame
// and show every later change through the pointer.
package main

import "fmt"

type Pos struct {
	Line, Col int
	marks     [3]int
}

var kept *Pos
var keptInt *int

func (p *Pos) Valid() bool { return p.Line > 0 }
func (p *Pos) Move(d int)  { p.Line += d; p.marks[d%3]++ }
func (p *Pos) Self() *Pos  { return p }
func (p *Pos) Keep()       { kept = p }
func (p *Pos) Col0() *int  { return &p.Col }
func (p *Pos) Down(n int) {
	if n > 0 {
		p.Line++
		p.Down(n - 1)
	}
}
func (p *Pos) DownKeep(n int) {
	if n > 0 {
		p.DownKeep(n - 1)
	} else {
		kept = p
	}
}
func (p Pos) String() string { return fmt.Sprintf("%d:%d %v", p.Line, p.Col, p.marks) }

// Later changes its receiver in calls it defers, which run before it
// returns.
func (p *Pos) Later() (line int) {
	defer p.Move(1)
	defer func() {
		if r := recover(); r != nil {
			p.Col = 99
			line = p.Line
		}
	}()
	func() { p.Line *= 10 }()
	var none []int
	return none[p.Line]
}

func add(p *int, v int)   { *p += v }
func twice(p *int)        { add(p, 1); add(p, 1) }
func same(p, q *int) bool { return p == q }
func keep(p *int)         { keptInt = p }

type Box[E any] struct{ v E }

func (b *Box[E]) Set(v E) { b.v = v }
func (b *Box[E]) Get() E  { return b.v }

func stays() {
	var p Pos
	fmt.Println(p.Valid())
	p.Move(1)
	p.Move(2)
	p.Down(3)
	fmt.Println(p.Valid(), p)
	n := 10
	add(&n, 5)
	twice(&n)
	fmt.Println(n, same(&n, &n), same(&p.Line, &p.Col))
	var arr [3]int
	add(&arr[1], 7)
	fmt.Println(arr, len(&arr))
	var l Pos
	l.Line = 2
	fmt.Println(l.Later(), l)
	var b Box[string]
	b.Set("boxed")
	fmt.Println(b.Get())
	for i := 0; i < 3; i++ {
		var q Pos
		q.Move(i + 1)
		fmt.Println(q)
	}
}

func escapes() {
	var p Pos
	p.Keep()
	p.Line = 42
	fmt.Println(kept.Line, kept == &p)
	var q Pos
	r := q.Self()
	r.Col = 9
	fmt.Println(q.Col)
	n := 1
	keep(&n)
	n = 2
	fmt.Println(*keptInt)
	var s Pos
	c := s.Col0()
	*c = 5
	fmt.Println(s.Col)
	var t Pos
	t.DownKeep(2)
	t.Line = 7
	fmt.Println(kept.Line)
	var u Pos
	f := u.Move
	f(1)
	fmt.Println(u.Line)
	var v Pos
	defer func() { fmt.Println("deferred", v.Line) }()
	defer v.Move(4)
	v.Line = 100
	var w Pos
	g := func() { w.Move(2) }
	g()
	fmt.Println(w.Line)
	var x [2]int
	sl := x[:]
	sl[0] = 3
	fmt.Println(x)
	done := make(chan bool)
	var y Pos
	go func() { y.Move(1); done <- true }()
	<-done
	fmt.Println(y.Line)
	var z int
	var anyp any = &z
	*anyp.(*int) = 11
	fmt.Println(z)
}

func main() {
	stays()
	escapes()
}
