// A program of the everyday kind: value and pointer receivers on array
// elements, slices sharing a backing array through append, embedding with
// a shadowed method, a binary tree built through nil receivers, deferred
// calls, fallthrough, method values and goto.
package main

import (
	"fmt"
	"strings"
)

type Vec struct{ X, Y int }

func (v Vec) Add(o Vec) Vec  { v.X += o.X; v.Y += o.Y; return v }
func (v *Vec) Scale(k int)   { v.X *= k; v.Y *= k }
func (v Vec) String() string { return fmt.Sprintf("(%d,%d)", v.X, v.Y) }

type Animal struct{ Name string }

func (a Animal) Speak() string  { return a.Name + " makes a sound" }
func (a Animal) Intro() string  { return "I am " + a.Name + ": " + a.Speak() }

type Dog struct {
	Animal
	Breed string
}

func (d Dog) Speak() string { return d.Name + " barks" }

type Tree struct {
	Val         int
	Left, Right *Tree
}

func (t *Tree) Insert(v int) *Tree {
	if t == nil {
		return &Tree{Val: v}
	}
	if v < t.Val {
		t.Left = t.Left.Insert(v)
	} else {
		t.Right = t.Right.Insert(v)
	}
	return t
}

func (t *Tree) InOrder(visit func(int)) {
	if t == nil {
		return
	}
	t.Left.InOrder(visit)
	visit(t.Val)
	t.Right.InOrder(visit)
}

func (t *Tree) Height() int {
	if t == nil {
		return 0
	}
	return 1 + max(t.Left.Height(), t.Right.Height())
}

func main() {
	pts := [3]Vec{{1, 2}, {3, 4}, {5, 6}}
	cp := pts
	cp[0].X = 100
	for i := range pts {
		pts[i].Scale(2)
	}
	for _, p := range pts {
		p.Scale(10)
	}
	fmt.Println(pts, cp, pts[1].Add(Vec{1, 1}))
	pp := &pts[2]
	pp.Scale(-1)
	fmt.Println(pts[2], *pp, pp)

	s := make([]int, 3, 10)
	t := append(s, 4)
	u := append(s, 5)
	fmt.Println(t[3], u[3], len(s), cap(t))
	w := s[1:2]
	w = append(w, 9)
	fmt.Println(s, w, len(w), cap(w))
	dst := make([]int, 2)
	n := copy(dst, []int{7, 8, 9})
	fmt.Println(n, dst)

	d := Dog{Animal{"rex"}, "lab"}
	fmt.Println(d.Speak(), "|", d.Intro(), "|", d.Animal.Speak())

	var root *Tree
	for _, v := range []int{5, 3, 8, 1, 4, 9, 7} {
		root = root.Insert(v)
	}
	var vals []string
	root.InOrder(func(v int) { vals = append(vals, fmt.Sprint(v)) })
	fmt.Println(strings.Join(vals, ","), root.Height(), root.Left.Right.Val)

	for i := 0; i < 3; i++ {
		defer func(n int) { fmt.Print("d", n, " ") }(i)
	}
	defer fmt.Println()

	var grid [3][4]int
	for i := range grid {
		for j := range grid[i] {
			grid[i][j] = i * j
		}
	}
	row := grid[2]
	row[3] = -1
	fmt.Println(grid[2], row, len(grid), len(grid[0]))

	switch x := 2; x {
	case 1:
		fmt.Println("one")
	case 2:
		fmt.Println("two")
		fallthrough
	case 3:
		fmt.Println("three")
	default:
		fmt.Println("other")
	}

	var m map[string]int
	fmt.Println(m["missing"], len(m), m == nil)
	vp := &Vec{1, 1}
	fn := vp.Scale
	fn(3)
	add := Vec{1, 1}.Add
	fmt.Println(*vp, add(Vec{2, 2}))
	var ifc fmt.Stringer = *vp
	vp.X = 0
	fmt.Println(ifc, vp)
	nested := &struct {
		A []int
		B map[string]*Vec
	}{[]int{1}, map[string]*Vec{"k": {1, 2}}}
	fmt.Printf("%v %+v\n", nested.A, *nested.B["k"])

	i := 0
retry:
	i++
	if i < 3 {
		goto retry
	}
	fmt.Println("i", i)
}
