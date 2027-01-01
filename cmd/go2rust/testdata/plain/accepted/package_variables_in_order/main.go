package main

import (
	"fmt"
	"os"

	"example.org/p_package_variables_in_order/alpha"
	"example.org/p_package_variables_in_order/beta"
)

type spot struct {
	x, y int
}

func step(n int) int {
	fmt.Println("step", n, base)
	return n + base
}

func at(n int) spot { return spot{n, n} }

func upTo(n int) []int {
	list := []int{}
	for i := range n {
		list = append(list, i)
	}
	return list
}

var (
	later   = step(earlier)
	earlier = step(1)
	base    = 10
	sum     = earlier + later
	own     = beta.Say("main")
	here    = at(3)
	half    = spot{x: 1}
	gaps    = [3]spot{1: {1, 2}}
	counted = upTo(4)
	picked  = counted[2]
	none    = os.Getenv("GO2RUST_NOT_SET")
	first   = "a"
	both    = first + "b"
	pair    = []string{first, both}
	same    = first == "a"
)

func show(s string) { fmt.Println(s) }

func main() {
	fmt.Println("main", later, earlier, sum, sum+1, -sum, earlier < later)
	fmt.Println(own, alpha.Name, beta.Name, beta.Hidden(), len(own), own == "main", own+both, own < both)
	show(own)
	text := own
	text += "!"
	fmt.Println(text, own)
	moved := here
	moved.x = 9
	fmt.Println(here.x, moved.x, here == moved, half.y, gaps[1].y, gaps[0].x)
	for i, n := range counted {
		fmt.Println(i, n)
	}
	names := map[int]string{2: "two"}
	sizes := map[string]int{"main": 4}
	fmt.Println(names[picked], sizes[own], !same)
	delete(names, picked)
	fmt.Println(len(names), both, pair[1])
	if none == "" {
		fmt.Println("not set")
	}
}
