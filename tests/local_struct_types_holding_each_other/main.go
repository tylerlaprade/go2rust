// Struct types declared in a function that hold each other: Item embeds
// Base, Order has a Base field, a *Base and a map of Items. Each is written
// as an anonymous struct at the top of the crate, whose fields name the
// others' anonymous structs.
package main

import "fmt"

func main() {
	type Base struct {
		ID   int
		Tags []string
	}
	type Item struct {
		Base
		Name string
	}
	type Order struct {
		Items  []Item
		Owner  Base
		Parent *Base
		ByName map[string]Item
	}
	it := Item{Base{1, []string{"a"}}, "pen"}
	it.ID++
	o := Order{Items: []Item{it}, Owner: Base{ID: 9}, ByName: map[string]Item{}}
	o.Items = append(o.Items, Item{Name: "cup"})
	o.ByName["pen"] = it
	o.Parent = &o.Owner
	o.Parent.ID = 10
	var zero Order
	fmt.Println(it.ID, it.Name, len(o.Items), o.Owner.ID, o.Items[1].ID, o.ByName["pen"].Tags)
	fmt.Printf("%+v\n", o.Items)
	fmt.Println(zero.Owner.ID, zero.Parent == nil, len(zero.ByName))
}
