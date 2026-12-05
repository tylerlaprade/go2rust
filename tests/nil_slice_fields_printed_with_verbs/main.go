package main

import "fmt"

type Base struct {
	ID   int
	Tags []string
}

type Item struct {
	Base
	Sizes []int
	Names map[string]int
}

func main() {
	it := &Item{Base: Base{ID: 1}}
	var plain Item
	fmt.Printf("%v %v %v\n", it.Tags, it.Sizes, it.Names)
	fmt.Printf("%d %q %v\n", it.Sizes, it.Tags, plain.Base.Tags)
	fmt.Printf("tags=%v id=%d\n", it.Tags, it.ID)
	fmt.Println(it.Tags, plain.Sizes, len(it.Tags))
	s := fmt.Sprintf("%v|%s", plain.Tags, it.Base.Tags)
	fmt.Println(s)
	it.Tags = append(it.Tags, "x")
	fmt.Printf("%v %q\n", it.Tags, it.Tags)
}
