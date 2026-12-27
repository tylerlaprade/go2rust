package main

import "fmt"

type counts map[int]int

type box struct{ m *counts }

func main() {
	x := 1
	bump := func() int { x++; return x }
	list := []*map[int]int{{x: bump(), 7: 7}, {x: x}}
	fmt.Println(*list[0], *list[1])
	byName := map[string]*counts{"m": {x: bump(), 8: x}}
	fmt.Println(*byName["m"])
	array := [1]*counts{{x: bump()}}
	fmt.Println(*array[0])
	b := box{&counts{x: bump()}}
	fmt.Println(*b.m)
}
