package main

import "fmt"

// A method that returns &s.items[i] or &s.arr[i] gives a pointer to the
// element, and a field of the element is read, assigned, added to and
// appended to through the call: inv.At(1).Qty += 5. The pointer was read
// as a cell and did not build. The goroutine makes the program use
// thread-safe cells.

type Item struct {
	Name string
	Qty  int
	Tags []string
}

type Inventory struct {
	items []Item
	arr   [2]Item
}

func (inv *Inventory) At(i int) *Item { return &inv.items[i] }

func (inv *Inventory) Slot(i int) *Item { return &inv.arr[i] }

func (it *Item) Bump() { it.Qty++ }

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	inv := &Inventory{items: []Item{{Name: "a", Qty: 1}, {Name: "b", Qty: 2}}}
	x := inv.At(0).Qty
	inv.At(0).Qty = 10
	inv.At(1).Qty += 5
	inv.At(1).Qty++
	inv.At(0).Tags = append(inv.At(0).Tags, "t")
	inv.At(0).Bump()
	inv.Slot(1).Qty = 4
	inv.Slot(1).Name = "s"
	fmt.Println(x, inv.items, inv.At(1).Name, inv.arr)
}
