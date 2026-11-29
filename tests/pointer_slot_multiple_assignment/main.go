package main

import (
	"errors"
	"fmt"
)

// A multiple assignment to *p sets what p points at: *p, ok = <-closed
// makes only m nil, and leaves the map already sent on queued as it was;
// *tail, tail = n, &n.next sets the old tail before tail moves on.

type box struct{ m map[string]int }

var global = map[string]int{"a": 1}

var calls []string

func f() int {
	calls = append(calls, "f")
	return 1
}

func g() *map[string]int {
	calls = append(calls, "g")
	return &global
}

type Node struct {
	v    int
	next *Node
}

func lookup(k string) (*Node, error) {
	if k == "" {
		return nil, errors.New("empty")
	}
	return &Node{v: len(k)}, nil
}

type inner struct{ X int }

type outer struct{ in inner }

// A target after *pp that is an array element or a field is written where
// it is, after *pp is set: a bounds check of a[i], or the nil o of
// o.in.X, panics only then, with p already moved to y.
func arrayElementAfterSlot(i int) {
	x, y := 1, 2
	p := &x
	pp := &p
	defer func() {
		fmt.Println("array element:", recover() != nil, *p)
	}()
	var a [1][1]int
	*pp, a[i][0] = &y, 1
	fmt.Println("written", *p, a)
}

func sliceElementAfterSlot(i int) {
	x, y := 1, 2
	p := &x
	pp := &p
	defer func() {
		fmt.Println("slice element:", recover() != nil, *p)
	}()
	s := make([][1]int, 1)
	*pp, s[i][0] = &y, 1
	fmt.Println("written", *p, s)
}

func fieldAfterSlot(o *outer) {
	x, y := 1, 2
	p := &x
	pp := &p
	defer func() {
		fmt.Println("field:", recover() != nil, *p)
	}()
	*pp, o.in.X = &y, 3
	fmt.Println("written", *p, o.in.X)
}

// A value that moves the slot's pointer, or changes a plain key, moves
// the write with it: gc reads p and k after the values, and key() before.
var keyOf = "a"

func keyCall() string {
	calls = append(calls, "keyCall")
	return "b"
}

func pointerMovedByValue() {
	a, b := 1, 2
	x, y := &a, &b
	p := &x
	keyed := map[string]int{}
	move := func() *int {
		p = &y
		keyOf = "c"
		return nil
	}
	*p, keyed[keyOf], keyed[keyCall()] = move(), 1, 2
	fmt.Println(x == nil, y == nil, keyed)
	calls = nil
}

// A target's operand that both reads and calls has only its call run
// before the values: num + bumpNum() reads num after numMover sets it.
var num = 0

func bumpNum() int {
	num = 1
	return 1
}

func numMover() *int {
	num = 10
	return nil
}

func operandCallBeforeValues() {
	numbered := map[int]int{}
	var q *int
	pq := &q
	*pq, numbered[num+bumpNum()] = numMover(), 3
	fmt.Println(numbered, q == nil)
}

// v.(int) is copied out where it is, before moveBox changes the box, and
// flag && on is evaluated where it is too.
type anyBox struct{ v any }

var held = &anyBox{v: 10}

var flagged = false

func zeroInt() int { return 0 }

func moveBox() *int {
	held.v = 20
	flagged = true
	return nil
}

func assertedOperandBeforeValues() {
	byInt := map[int]int{}
	byFlag := map[bool]int{}
	var q *int
	pq := &q
	*pq, byInt[held.v.(int)+zeroInt()], byFlag[flagged && true] = moveBox(), 9, 1
	fmt.Println(byInt, byFlag)
}

// A slice expression and a conversion that makes a slice of its own are
// evaluated where they are, before rebind replaces s and label.
var sliced = []int{0}
var other2 = []int{0}
var label = "ab"

func rebind() *int {
	sliced = other2
	label = ""
	return nil
}

type itemsBox struct {
	items []int
	n     int
}

var addressed []int

func one() int { return 1 }

func rebindAddressed() *int {
	addressed = []int{0}
	return new(int)
}

// &itemsBox{addressed, one()} runs one() with the values, but reads
// addressed where the literal is made, after rebindAddressed().
func addressedLiteralAfterSlot() {
	a := []int{0}
	addressed = a
	q := new(int)
	pp := &q
	*pp, (&itemsBox{addressed, one()}).items[0] = rebindAddressed(), 9
	fmt.Println(a[0], addressed[0])
}

func slicedOperandBeforeValues() {
	var q *int
	pq := &q
	*pq, sliced[:][0], []byte(label)[1] = rebind(), 3, 'x'
	fmt.Println(sliced, other2, len(label))

	// A map literal is made where it is too, holding the slice row held
	// before swap replaced it.
	row := []int{0}
	first := row
	swap := func() *int {
		row = []int{0}
		return nil
	}
	*pq, map[int][]int{0: row}[0][0] = swap(), 5
	fmt.Println(first, row)
}

// A conversion between slice types, and an array, slice or struct
// literal, read s where they are used, after swap replaced it; m[1<<n]
// takes the key's type.
type ints []int

func literalOperandsAfterValues() {
	y := 2
	q := &y
	pq := &q
	s := []int{0}
	first := s
	swap := func() *int { s = []int{0}; return &y }
	*pq, ints(s)[0] = swap(), 7
	fmt.Println(first, s)
	first = s
	*pq, [1][]int{s}[0][0] = swap(), 9
	fmt.Println(first, s)
	first = s
	*pq, [][]int{s}[0][0] = swap(), 11
	fmt.Println(first, s)
	first = s
	*pq, struct{ items []int }{s}.items[0] = swap(), 12
	fmt.Println(first, s)
	n := 3
	byShift := map[uint64]int{}
	*pq, byShift[1<<n] = &y, 8
	fmt.Println(byShift)
}

// A literal that boxes a variable into an interface boxes it where the
// literal is, before the values' calls run: the keys are what k held then.
func boxedLiteralElementsBeforeValues() {
	y := 2
	q := &y
	pq := &q
	k := 1
	byOK := map[bool]int{}
	setK := func() *int { k = 5; return &y }
	*pq, byOK[[1]any{k}[0] == 1], byOK[struct{ K any }{k + 10}.K == 15] = setK(), 9, 8
	fmt.Println(byOK, k)
}

// A slot compared with nil in a target's key keeps its type: byNil[q ==
// nil] is a bool key.
func slotNilCompareKey() {
	x, y := 1, 2
	px, py := &x, &y
	p, q := &px, &py
	byNil := map[bool]int{}
	*p, byNil[q == nil] = nil, 7
	fmt.Println(px == nil, byNil[false], len(byNil))
	var r **int
	*q, byNil[r == nil] = px, 8
	fmt.Println(py == nil, byNil[true])
}

func main() {
	addressedLiteralAfterSlot()
	pointerMovedByValue()
	literalOperandsAfterValues()
	boxedLiteralElementsBeforeValues()
	slotNilCompareKey()
	slicedOperandBeforeValues()
	assertedOperandBeforeValues()
	operandCallBeforeValues()
	arrayElementAfterSlot(0)
	arrayElementAfterSlot(2)
	sliceElementAfterSlot(0)
	sliceElementAfterSlot(2)
	fieldAfterSlot(&outer{})
	fieldAfterSlot(nil)
	blankX := 4
	blankP := &blankX
	blankPP := &blankP
	_ = blankPP
	fmt.Println(**blankPP)

	m := map[string]int{"a": 1}
	queued := make(chan map[string]int, 1)
	queued <- m
	closed := make(chan map[string]int)
	close(closed)
	p := &m
	var ok bool
	*p, ok = <-closed
	fmt.Println(m == nil, ok, len(<-queued))

	full := make(chan map[string]int, 1)
	full <- map[string]int{"x": 1, "y": 2}
	*p, ok = <-full
	fmt.Println(len(m), ok)

	var head *Node
	tail := &head
	for i := 1; i <= 3; i++ {
		n := &Node{v: i}
		*tail, tail = n, &n.next
	}
	for n := head; n != nil; n = n.next {
		fmt.Print(n.v, " ")
	}
	fmt.Println()

	var found *Node
	slot := &found
	var err error
	*slot, err = lookup("abc")
	fmt.Println(found.v, err)
	*slot, err = lookup("")
	fmt.Println(found == nil, err)

	// The targets are written left to right: m ends up the second map.
	pm := &m
	*pm, m = map[string]int{"first": 1}, map[string]int{"second": 2}
	fmt.Println(m)
	var tag string
	*pm, tag = map[string]int{"third": 3}, "t"
	fmt.Println(m, tag)

	// A target's operands are read before any slot is set: m["x"] goes
	// into the map m held before *pmm replaced it.
	mm := map[string]int{"old": 1}
	pmm := &mm
	*pmm, mm["x"] = map[string]int{"new": 2}, 3
	fmt.Println(mm)
	var bx box
	pb := &bx.m
	bx.m = map[string]int{}
	arr := [2]int{}
	*pb, arr[1], bx.m["y"] = map[string]int{"z": 1}, 9, 4
	fmt.Println(bx.m, arr)

	// A target before *pp has its operands read before the slot's
	// pointer: f() runs before g().
	order := []int{0, 0}
	order[f()], *g() = 7, nil
	fmt.Println(order, global == nil, calls)

	counts := map[string]int{"k": 1}
	pc := &counts
	*pc, _ = map[string]map[string]int{"o": {"z": 9}}["o"]
	fmt.Println(counts)
}
