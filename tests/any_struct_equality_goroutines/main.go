// Interface values that hold a struct, an array, a defined type or a
// pointer compare their dynamic values as Go does (#423), here with a
// goroutine comparing them too.
package main

import "fmt"

type Pkg struct{ n int }

type Point struct{ X, Y int }

type Segment struct {
	From, To Point
	Label    string
}

type Node struct {
	next *Node
	v    int
}

type Celsius float64

type Grid [2]int

type Shape interface{ Area() int }

type Square struct{ side int }

func (s Square) Area() int { return s.side * s.side }

func classify(v any) string {
	switch v {
	case Point{0, 0}:
		return "origin"
	case Pkg{1}:
		return "first"
	case nil:
		return "nil"
	}
	return "other"
}

func main() {
	var p any = Pkg{5}
	var q any = Pkg{5}
	fmt.Println(p == any(Pkg{5}), p == q, p == any(Pkg{6}), p != q)

	var s1 any = Segment{Point{1, 2}, Point{3, 4}, "a"}
	var s2 any = Segment{From: Point{1, 2}, To: Point{3, 4}, Label: "a"}
	var s3 any = Segment{Point{1, 2}, Point{3, 5}, "a"}
	fmt.Println(s1 == s2, s1 == s3)

	n := &Node{v: 1}
	m := &Node{v: 1}
	var a1, a2, a3 any = n, n, m
	fmt.Println(a1 == a2, a1 == a3)
	var nilA, nilB *Node
	var b1, b2 any = nilA, nilB
	fmt.Println(b1 == b2, b1 == nil, b1 == a1)
	var e1, e2 any
	var c1, c2 any = &e1, &e2
	fmt.Println(c1 == c2, c1 == any(&e1))

	var c any = Celsius(1.5)
	fmt.Println(c == any(Celsius(1.5)), c == any(1.5))
	var g any = Grid{1, 2}
	fmt.Println(g == any(Grid{1, 2}), g == any(Grid{2, 1}))

	fmt.Println(classify(Point{}), classify(Pkg{1}), classify(Pkg{2}), classify(nil))

	var sh1, sh2 Shape = Square{2}, Square{2}
	var sh3 Shape = Square{3}
	fmt.Println(sh1 == sh2, sh1 == sh3)

	done := make(chan bool)
	go func() {
		done <- p == q && s1 != s3
	}()
	fmt.Println(<-done)

	// An interface holding a pointer to itself compares without taking
	// its own lock twice.
	var self1, self2 any
	p1, p2 := &self1, &self2
	self1 = p1
	self2 = p2
	fmt.Println(self1 == self2, self1 == self1)

	seen := []any{Point{1, 1}, Pkg{1}, "x", 3}
	count := 0
	for _, v := range seen {
		if v == any(Point{1, 1}) || v == any(3) {
			count++
		}
	}
	for i, v := range seen {
		if v == seen[i] {
			count++
		}
	}
	fmt.Println(count, seen[0] == any(Point{1, 1}), seen[1] == seen[1])
	byKey := map[string]any{"p": Point{2, 2}}
	fmt.Println(byKey["p"] == any(Point{2, 2}), byKey["p"] == any(Point{2, 3}))
}
