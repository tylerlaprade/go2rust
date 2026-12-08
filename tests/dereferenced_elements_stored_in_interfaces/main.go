package main

import "fmt"

type Named interface{ GetName() string }

type Item struct {
	Name string
	Next *Item
}

func (i Item) GetName() string { return i.Name }

type Holder struct{ N Named }

func first(items []*Item) Named { return *items[0] }

func main() {
	items := []*Item{{Name: "a"}, {Name: "b"}}
	items[0].Next = items[1]
	ns := []Named{*items[0], *items[1]}
	var n Named = *items[1]
	n2 := Named(*items[0].Next)
	v := *items[0]
	m := map[string]Named{"k": *items[1]}
	h := Holder{N: *items[0]}
	var a any = *items[1]
	r := first(items)
	items[0].Name = "z"
	items[1].Name = "y"
	fmt.Println(ns[0].GetName(), ns[1].GetName(), n.GetName(), n2.GetName(), v.Name, m["k"].GetName(), h.N.GetName(), a.(Item).Name, r.GetName())
	fmt.Println(*items[1], a)
}
