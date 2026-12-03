package main

import "fmt"

// A pointer to an array or slice element prints as Go prints the pointer:
// through its String method, or as &{...}, by Println, Printf and Sprint.
type Vec struct{ X, Y int }

func (v Vec) String() string { return fmt.Sprintf("(%d,%d)", v.X, v.Y) }

type Cell struct{ N int }

type Box struct{ W int }

func (b *Box) String() string { return fmt.Sprint("box ", b.W) }

// The same program with a goroutine, so every value is behind a lock.
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	arr := [3]Vec{{1, 2}, {3, 4}, {5, 6}}
	p := &arr[1]
	p.X = 30
	fmt.Println(p, *p, arr[1])
	fmt.Printf("%v %+v %s\n", p, p, p)
	s := fmt.Sprint(p)
	fmt.Println(s)

	sl := []Vec{{7, 8}, {9, 10}}
	q := &sl[0]
	q.Y = 80
	fmt.Println(q, sl)

	cells := [2]Cell{{1}, {2}}
	c := &cells[1]
	c.N = 20
	fmt.Println(c, cells)
	fmt.Printf("%v %+v\n", c, c)

	boxes := [2]Box{{1}, {2}}
	b := &boxes[0]
	b.W = 10
	fmt.Println(b, boxes[0].W)

	var r *Vec
	if len(sl) > 5 {
		r = &arr[0]
	}
	fmt.Println(r == nil)
	r = &arr[2]
	fmt.Println(r)
}
