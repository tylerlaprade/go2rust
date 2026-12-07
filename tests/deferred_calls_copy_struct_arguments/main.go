package main

import "fmt"

type Item struct {
	Name string
	Qty  int
	Pos  [2]int
	Tags []string
}

func show(label string, it Item) { fmt.Println(label, it.Name, it.Qty, it.Pos, it.Tags) }

func report(label string, items [2]Item) {
	fmt.Println(label, items[0].Qty, items[1].Name)
}

func run() {
	it := Item{Name: "c", Tags: []string{"t"}}
	grid := [2]Item{{Name: "g0"}, {Name: "g1"}}
	defer func(snapshot Item) { fmt.Println("literal:", snapshot.Name, snapshot.Qty, it.Qty) }(it)
	defer show("named:", it)
	defer fmt.Println("print:", it.Name, it)
	defer report("array:", grid)
	defer func(g [2]Item, p [2]int) { fmt.Println("literal array:", g[0].Qty, g[1].Name, p) }(grid, it.Pos)
	it.Qty = 3
	it.Name = "renamed"
	it.Pos[0] = 9
	it.Tags[0] = "shared"
	grid[0].Qty = 7
	grid[1].Name = "changed"
	fmt.Println("end of run:", it.Qty, grid[0].Qty)
}

func main() {
	run()
}
