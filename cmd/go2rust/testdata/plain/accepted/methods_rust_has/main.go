package main

import "fmt"

type Box struct {
	Name  string
	Items [2]int
}

func (b Box) Clone() Box { return Box{b.Name + "'", b.Items} }

func (b Box) ToString() string { return "box " + b.Name }

func (b Box) Len() int { return len(b.Items) + 100 }

func (b Box) Get(i int) int { return b.Items[i] * 2 }

func (b Box) Push(n int) Box { return Box{b.Name, [2]int{n, n}} }

func (b Box) Eq(n int) bool { return len(b.Items) == n }

func (b Box) Default() string { return "default " + b.Name }

func (b Box) Into() int { return 9 }

func (b Box) Iter() int { return 8 }

func (b Box) Borrow() int { return 7 }

func (b Box) Cmp(n int) int { return n }

type Shelf struct {
	Boxes [2]Box
	First Box
}

func show(b Box) string { return b.Name }

func main() {
	a := Box{"a", [2]int{1, 2}}
	b := a
	fmt.Println(a.Name, b.Name, show(a), show(b))
	c := a.Clone()
	fmt.Println(c.Name, c.Clone().Name, a.Name)
	s := Shelf{[2]Box{a, c}, a}
	t := s
	fmt.Println(s.First.Name, t.First.Name, t.Boxes[1].Name)
	for _, box := range []Box{a, c} {
		kept := box
		box.Name += "!"
		fmt.Println(kept.Name, box.Name)
	}
	fmt.Println(a.ToString(), a.Len(), a.Get(1), a.Push(5).Get(0), a.Eq(2))
	fmt.Println(a.Default(), a.Into(), a.Iter(), a.Borrow(), a.Cmp(4))
	var zero Box
	fmt.Println(zero.Name == "", zero.Len())
}
