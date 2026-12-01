package main

import (
	"bytes"
	"go/ast"
	"go/parser"
	"go/printer"
	"go/token"
	"strings"
	"testing"
)

// rewritePointerSlotsSource runs the **T rewrite on one file and returns
// the rewritten source, or false when the rewrite keeps the file.
func rewritePointerSlotsSource(t *testing.T, src string) (string, bool) {
	t.Helper()
	fset := token.NewFileSet()
	file, err := parser.ParseFile(fset, "main.go", src, parser.ParseComments)
	if err != nil {
		t.Fatalf("ParseFile: %v", err)
	}
	ti, err := NewTypeInfo([]*ast.File{file}, fset)
	if err != nil {
		t.Fatalf("NewTypeInfo: %v", err)
	}
	files, ok := rewritePointerSlots("", []*ast.File{file}, fset, ti.info, nil)
	if !ok {
		return "", false
	}
	if _, err := NewTypeInfo(files, fset); err != nil {
		t.Fatalf("the rewrite does not type-check: %v", err)
	}
	var buf bytes.Buffer
	if err := printer.Fprint(&buf, fset, files[0]); err != nil {
		t.Fatalf("Fprint: %v", err)
	}
	return buf.String(), true
}

func TestPointerSlotsRebindThePointer(t *testing.T) {
	out, ok := rewritePointerSlotsSource(t, `package main

type Node struct {
	v    int
	next *Node
}

func push(pp **Node, v int) { *pp = &Node{v, *pp} }

func main() {
	var head *Node
	push(&head, 1)
	links := [2]*Node{}
	push(&links[1], 2)
	n := &Node{}
	push(&n.next, 3)
	if pp := new(*Node); *pp == nil {
		push(pp, 4)
	}
}
`)
	if !ok {
		t.Fatal("the rewrite kept the file")
	}
	for _, want := range []string{
		"type __ptrSlot_Node struct",
		"pp __ptrSlot_Node, v int", "pp.set(&Node{v, pp.get()})",
		"head = __slot_v",
		"(&links, 1)",
		"(n)",
		"pp.get() == nil",
	} {
		if !strings.Contains(out, want) {
			t.Errorf("missing %q in:\n%s", want, out)
		}
	}
}

func TestPointerSlotsKeepAPackageTheyCannotRewrite(t *testing.T) {
	cases := map[string]string{
		"two **T compared": `package main

func same(a, b **int) bool { return a == b }

func main() {
	var p *int
	_ = same(&p, &p)
}
`,
		"a field of a pointer receiver": `package main

type List struct{ head *int }

func set(pp **int, v *int) { *pp = v }

func (l *List) reset(v int) { set(&l.head, &v) }

func main() { (&List{}).reset(1) }
`,
		"a slotted variable whose address is also kept": `package main

import "fmt"

func set(pp **int, v *int) { *pp = v }

func main() {
	var p *int
	v := 1
	set(&p, &v)
	fmt.Printf("%T\n", &p)
}
`,
		"&*pp, which panics for a nil pp": `package main

func same(pp **int) **int { return &*pp }

func main() {
	var p *int
	_ = same(&p)
}
`,
		"a field promoted through an embedded pointer": `package main

type Inner struct{ P *int }

type Outer struct{ *Inner }

func set(pp **int, v *int) { *pp = v }

func main() {
	o := Outer{&Inner{}}
	v := 1
	set(&o.P, &v)
}
`,
		"a method another package's interface may name": `package main

import "flag"

type S struct{}

func (S) Set(pp **int) error { return nil }

func main() {
	var p *int
	_ = S{}.Set(&p)
	_ = flag.Parse
}
`,
		"*pp in a multiple assignment that is an if's init": `package main

func main() {
	m := map[string]int{}
	p := &m
	ch := make(chan map[string]int)
	close(ch)
	var ok bool
	if *p, ok = <-ch; ok {
		return
	}
}
`,
		"a field promoted through an embedded pointer after *pp": `package main

type Inner struct{ X int }

type Outer struct{ *Inner }

func main() {
	o := Outer{&Inner{}}
	p := &o.Inner
	*p, o.X = &Inner{X: 2}, 3
}
`,
		"only an address converted to an interface": `package main

import "fmt"

func main() {
	var p *int
	fmt.Printf("%T\n", &p)
}
`,
	}
	for name, src := range cases {
		t.Run(name, func(t *testing.T) {
			if out, ok := rewritePointerSlotsSource(t, src); ok {
				t.Fatalf("the rewrite changed the file:\n%s", out)
			}
		})
	}
}

func TestPointerSlotsCoverMapPointers(t *testing.T) {
	out, ok := rewritePointerSlotsSource(t, `package main

func add(m *map[string]int, k string) {
	if *m == nil {
		*m = map[string]int{}
	}
	(*m)[k]++
}

func main() {
	var counts map[string]int
	add(&counts, "a")
}
`)
	if !ok {
		t.Fatal("the rewrite kept the file")
	}
	for _, want := range []string{"type __ptrSlot_map_string_int struct", "m.set(map[string]int{})", "(m.get())[k]++"} {
		if !strings.Contains(out, want) {
			t.Errorf("missing %q in:\n%s", want, out)
		}
	}
}

// &map[K]V{...} and &M{...} are slots of a new variable the literal starts
// in, so *p = nil leaves p itself non-nil.
func TestPointerSlotsCoverMapLiteralAddresses(t *testing.T) {
	out, ok := rewritePointerSlotsSource(t, `package main

import "fmt"

type M map[string]int

func main() {
	p := &map[string]int{"a": 1}
	*p = nil
	q := &M{"b": 2}
	fmt.Println(p == nil, *p == nil, len(*q))
}
`)
	if !ok {
		t.Fatal("the rewrite kept the file")
	}
	for _, want := range []string{
		`var __slot_p1 map[string]int = map[string]int{"a": 1}`,
		`var __slot_p3 M = M{"b": 2}`,
		"p.set(nil)",
		"p.get == nil",
	} {
		if !strings.Contains(out, want) {
			t.Errorf("missing %q in:\n%s", want, out)
		}
	}
}

func TestPointerSlotsKeepTheIndexTypeAndAvoidSourceNames(t *testing.T) {
	out, ok := rewritePointerSlotsSource(t, `package main

type Index int

func set(pp **int, v *int) { *pp = v }

func main() {
	__slot_v3 := 7
	links := make([]*int, 2)
	var i Index = 1
	set(&links[i], &__slot_v3)
}
`)
	if !ok {
		t.Fatal("the rewrite kept the file")
	}
	if !strings.Contains(out, "Index) __ptrSlot_int") {
		t.Errorf("the index parameter does not keep its type:\n%s", out)
	}
	if strings.Count(out, "__slot_v3") != 2 {
		t.Errorf("a generated name shadows the program's __slot_v3:\n%s", out)
	}
}

// A multiple assignment to *pp becomes a block that reads each slot's
// pointer first, assigns a variable in place of *pp and sets the slot with
// it, so the map *p, ok = <-ch receives replaces m's handle rather than
// clearing the map m shares with a value already sent (#346).
// TestPointerSlotsReadPlainOperandsAfterTheValues checks that a slot's
// pointer and a target's plain operands are read after the assignment's
// values, as gc reads them: a value that moves p, or changes k, moves the
// write with it. A target's operand that calls is still read first.
func TestPointerSlotsReadPlainOperandsAfterTheValues(t *testing.T) {
	out, ok := rewritePointerSlotsSource(t, `package main

var k = "a"

func key() string { return "b" }

func main() {
	a, b := 1, 2
	x, y := &a, &b
	p := &x
	m := map[string]int{}
	f := func() *int {
		p = &y
		k = "c"
		return nil
	}
	*p, m[k], m[key()], m[k+key()] = f(), 1, 2, 3
}
`)
	if !ok {
		t.Fatal("the rewrite kept the file")
	}
	values := strings.Index(out, "= f(), 1, 2, 3")
	if values < 0 {
		t.Fatalf("missing the values' assignment:\n%s", out)
	}
	for _, plain := range []string{" := p\n", " := k\n", " := m\n"} {
		if at := strings.Index(out, plain); at < values {
			t.Errorf("%q should be read after the values:\n%s", strings.TrimSpace(plain), out)
		}
	}
	if at := strings.Index(out, " := key()"); at < 0 || at > values {
		t.Errorf("key() should be called before the values:\n%s", out)
	}
	// k + key(): key() runs before the values, k is read after them.
	if strings.Count(out[:values], " := key()") != 2 || !strings.Contains(out[values:], " := k + __slot_c") {
		t.Errorf("k + key() should have only its call staged:\n%s", out)
	}
}

// TestPointerSlotsStageAssertionsAndShortCircuits checks that v.(int) and
// on && ok, in a target's operand, are evaluated before the values, as gc
// evaluates them where they are, while v.(*int), one pointer, is read after.
func TestPointerSlotsStageAssertionsAndShortCircuits(t *testing.T) {
	out, ok := rewritePointerSlotsSource(t, `package main

type box struct{ v, w any }

var b = &box{v: 1, w: new(int)}

var on = true

func move() *int { return nil }

func main() {
	x := 0
	p := &x
	pp := &p
	m := map[int]int{}
	n := map[bool]int{}
	ptrs := map[*int]int{}
	s := []int{0}
	label := "ab"
	*pp, m[b.v.(int)], n[on && true], ptrs[b.w.(*int)], s[:][0], []byte(label)[0], map[int][]int{0: s}[0][0] = move(), 1, 2, 3, 4, 'x', 5
}
`)
	if !ok {
		t.Fatal("the rewrite kept the file")
	}
	values := strings.Index(out, "= move(), 1, 2, 3, 4, 'x', 5")
	if values < 0 {
		t.Fatalf("missing the values' assignment:\n%s", out)
	}
	before, after := out[:values], out[values:]
	if !strings.Contains(before, ":= map[int][]int{0: s}") {
		t.Errorf("the map literal should be made before the values:\n%s", out)
	}
	if !strings.Contains(before, ":= s[:]") || !strings.Contains(before, ":= []byte(label)") {
		t.Errorf("s[:] and []byte(label) should be evaluated before the values:\n%s", out)
	}
	if !strings.Contains(before, ":= b.v.(int)") || !strings.Contains(before, ":= on && true") {
		t.Errorf("b.v.(int) and on && true should be evaluated before the values:\n%s", out)
	}
	if !strings.Contains(after, ":= b.w.(*int)") {
		t.Errorf("b.w.(*int) should be read after the values:\n%s", out)
	}
}

// TestPointerSlotsReadLiteralsAndConversionsInPlace checks the rest of
// gc's order for a target's operands: S(s) and an array literal are read
// after the values, a map[any] key boxes k before them, (*p)["x"] reads
// the slot p after them, and m[nil] and m[1<<n] take the key's type.
func TestPointerSlotsReadLiteralsAndConversionsInPlace(t *testing.T) {
	out, ok := rewritePointerSlotsSource(t, `package main

type S []int

func move() *int { return nil }

func main() {
	x := 0
	q := &x
	pq := &q
	s := []int{0}
	k := 1
	byAny := map[any]int{}
	byPtr := map[*int]int{}
	byShift := map[uint64]int{}
	n := 3
	mm := map[string]int{}
	pm := &mm
	*pq, S(s)[0], [1][]int{s}[0][0], byAny[k], byPtr[nil], byShift[1<<n], (*pm)["x"] = move(), 1, 2, 3, 4, 5, 6
}
`)
	if !ok {
		t.Fatal("the rewrite kept the file")
	}
	values := strings.Index(out, "= move(), 1, 2, 3, 4, 5, 6")
	if values < 0 {
		t.Fatalf("missing the values' assignment:\n%s", out)
	}
	before, after := out[:values], out[values:]
	for _, want := range []string{":= S(s)", ":= [1][]int{s}", "*int = nil", "uint64 = 1 << n"} {
		if !strings.Contains(after, want) {
			t.Errorf("%q should be read after the values:\n%s", want, out)
		}
	}
	if !strings.Contains(before, "} = k\n") {
		t.Errorf("byAny[k] should box k before the values:\n%s", out)
	}
	if strings.Contains(before, ".get()") {
		t.Errorf("(*pm) should be read after the values:\n%s", out)
	}
}

// TestPointerSlotsKeepTargetPlacesAfterASlot checks that a target written
// after a slot set keeps an array element or a field as a place, as gc
// does: a[i][0] is not &a[i] taken before the writes to its left, so its
// bounds check runs at its write, and s.Inner.X follows s at its write.
func TestPointerSlotsKeepTargetPlacesAfterASlot(t *testing.T) {
	out, ok := rewritePointerSlotsSource(t, `package main

type Inner struct{ X int }

type Outer struct{ Inner Inner }

func main() {
	m := map[string]int{}
	p := &m
	var s *Outer
	i := 2
	var a [1][1]int
	*p, a[i][0], s.Inner.X = nil, 1, 2
	x := 0
	q := &x
	qq := &q
	_ = qq
}
`)
	if !ok {
		t.Fatal("the rewrite kept the file")
	}
	if strings.Contains(out, "&a") || strings.Contains(out, "&s") {
		t.Errorf("an array element or a field should stay a place, not an address:\n%s", out)
	}
	for _, want := range []string{" := i", " := s", "a[__slot_o", ".Inner.X = __slot_v"} {
		if !strings.Contains(out, want) {
			t.Errorf("missing %q in:\n%s", want, out)
		}
	}
	set := strings.Index(out, ".set(__slot_v")
	write := strings.Index(out, "a[__slot_o")
	if set < 0 || write < 0 {
		t.Fatalf("missing the slot set or the element write:\n%s", out)
	}
	if !strings.Contains(out[set:], "a[__slot_o") {
		t.Errorf("a[i][0] should be written after the slot is set:\n%s", out)
	}
}

func TestPointerSlotsCoverMultipleAssignments(t *testing.T) {
	out, ok := rewritePointerSlotsSource(t, `package main

type Node struct {
	v    int
	next *Node
}

func main() {
	m := map[string]int{"a": 1}
	p := &m
	ch := make(chan map[string]int)
	close(ch)
	var ok bool
	*p, ok = <-ch
	var head *Node
	tail := &head
	n := &Node{v: 1}
	*tail, tail = n, &n.next
	counts := map[string]int{}
	*p, counts["x"] = map[string]int{}, 1
	_, _ = ok, head
}
`)
	if !ok {
		t.Fatal("the rewrite kept the file")
	}
	for _, want := range []string{
		"var __slot_v",
		"= <-ch",
		"ok = __slot_v",
		".set(__slot_v",
		"__ptrSlot_Node{get: func() *Node {",
	} {
		if !strings.Contains(out, want) {
			t.Errorf("missing %q in:\n%s", want, out)
		}
	}
	// counts["x"] is written through the map counts held before the slot
	// was set.
	if !strings.Contains(out, " := counts") || !strings.Contains(out, "string = \"x\"") {
		t.Errorf("counts and \"x\" should be read before the slot is set:\n%s", out)
	}
	// A target after *tail is written after tail's slot is set.
	if read, after := strings.Index(out, ":= tail"), strings.Index(out, "tail = __slot_v"); read < 0 || after < read || !strings.Contains(out[read:after], ".set(__slot_v") {
		t.Errorf("the targets should be written left to right:\n%s", out)
	}
	// tail's slot is read before the assignment, and tail is rebound
	// after the slot is set.
	read := strings.Index(out, ":= tail")
	rebind := strings.Index(out, "tail = __slot_v")
	if read < 0 || rebind < 0 || read > rebind {
		t.Errorf("tail's slot should be read before tail is rebound:\n%s", out)
	}
}

// TestPointerSlotsCoverASelectReceive checks that case *p, ok = <-ch, with
// p a *map, receives into temporaries and sets p's slot first thing in the
// case's body, where Go assigns the targets once the case is chosen.
func TestPointerSlotsCoverASelectReceive(t *testing.T) {
	out, ok := rewritePointerSlotsSource(t, `package main

func main() {
	ch := make(chan map[string]int, 1)
	ch <- map[string]int{}
	var target map[string]int
	p := &target
	var ok bool
	select {
	case *p, ok = <-ch:
		(*p)["t"] = 2
	}
	_ = ok
}
`)
	if !ok {
		t.Fatal("the rewrite kept the file")
	}
	comm := strings.Index(out, ":= <-ch:")
	set := strings.Index(out, ".set(")
	body := strings.Index(out, `p.get())["t"] = 2`)
	if comm < 0 || set < comm || body < set {
		t.Fatalf("the case should receive into temporaries and set the slot first:\n%s", out)
	}
}

// TestPointerSlotsBoxLiteralElementsInPlace checks that an element a
// literal boxes into an interface is read before the values' calls, as gc
// boxes it where the literal is: m[[1]any{k}[0]] keys by what k held
// before move() ran. A constant element is not read early.
func TestPointerSlotsBoxLiteralElementsInPlace(t *testing.T) {
	out, ok := rewritePointerSlotsSource(t, `package main

func move() *int { return nil }

func main() {
	x := 0
	q := &x
	pq := &q
	k := 1
	m := map[any]int{}
	*pq, m[[1]any{k}[0]], m[struct{ K any }{K: k}.K], m[[1]any{2}[0]] = move(), 1, 2, 3
}
`)
	if !ok {
		t.Fatal("the rewrite kept the file")
	}
	values := strings.Index(out, "= move(), 1, 2, 3")
	if values < 0 {
		t.Fatalf("missing the values' assignment:\n%s", out)
	}
	before := out[:values]
	if strings.Count(before, " := k\n") != 2 {
		t.Errorf("both literals should box k before the values:\n%s", out)
	}
	if strings.Contains(before, ":= 2\n") {
		t.Errorf("a constant element should not be read before the values:\n%s", out)
	}
}

// TestPointerSlotsBoxMapIndexKeysInPlace checks that the key a map[any]
// index boxes in a target's operand is read before the values' calls, as
// gc boxes it where the index is: a[m[k]] looks up what k held before
// move() ran.
func TestPointerSlotsBoxMapIndexKeysInPlace(t *testing.T) {
	out, ok := rewritePointerSlotsSource(t, `package main

func move() *int { return nil }

func main() {
	x := 0
	q := &x
	pq := &q
	k := 1
	m := map[any]int{}
	a := []int{0, 0}
	*pq, a[m[k]], a[m[2]] = move(), 1, 2
}
`)
	if !ok {
		t.Fatal("the rewrite kept the file")
	}
	values := strings.Index(out, "= move(), 1, 2")
	if values < 0 {
		t.Fatalf("missing the values' assignment:\n%s", out)
	}
	before := out[:values]
	if strings.Count(before, " := k\n") != 1 {
		t.Errorf("m[k] should box k before the values:\n%s", out)
	}
	if strings.Contains(before, ":= 2\n") {
		t.Errorf("a constant key should not be read before the values:\n%s", out)
	}
}

// TestPointerSlotsStageAShortCircuitKeyWithItsType checks that an && staged
// out of a map[Flag]int key is declared a Flag, the type its context gives
// the untyped bool, so the key still has the map's key type.
func TestPointerSlotsStageAShortCircuitKeyWithItsType(t *testing.T) {
	out, ok := rewritePointerSlotsSource(t, `package main

type Flag bool

func main() {
	x := 0
	q := &x
	pq := &q
	i, j := 0, 0
	m := map[Flag]int{}
	*pq, m[i == 0 && j == 0] = nil, 7
}
`)
	if !ok {
		t.Fatal("the rewrite kept the file")
	}
	if !strings.Contains(out, " Flag = i == 0 && j == 0") {
		t.Errorf("the staged key should be declared a Flag:\n%s", out)
	}
}
