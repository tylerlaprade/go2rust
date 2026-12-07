package main

import (
	"fmt"
	"sort"
	"sync"
)

type Item struct {
	Name string
	Qty  int
	Pos  [2]int
	Tags []string
}

var (
	wg    sync.WaitGroup
	mu    sync.Mutex
	lines []string
)

func record(format string, args ...any) {
	mu.Lock()
	defer mu.Unlock()
	lines = append(lines, fmt.Sprintf(format, args...))
}

func show(label string, it Item) { fmt.Println(label, it.Name, it.Qty, it.Pos, it.Tags) }

func watch(label string, it Item, start chan bool) {
	defer wg.Done()
	<-start
	record("%s %s %d %v %v", label, it.Name, it.Qty, it.Pos, it.Tags)
}

func report(label string, items [2]Item, start chan bool) {
	defer wg.Done()
	<-start
	record("%s %d %s", label, items[0].Qty, items[1].Name)
}

func run() {
	it := Item{Name: "c", Tags: []string{"t"}}
	grid := [2]Item{{Name: "g0"}, {Name: "g1"}}
	start := make(chan bool)
	defer func(snapshot Item) { fmt.Println("deferred literal:", snapshot.Name, snapshot.Qty, it.Qty) }(it)
	defer show("deferred named:", it)
	wg.Add(3)
	go watch("go named:", it, start)
	go report("go array:", grid, start)
	go func(snapshot Item) {
		defer wg.Done()
		<-start
		record("go literal: %s %d", snapshot.Name, snapshot.Qty)
	}(it)
	it.Qty = 3
	it.Name = "renamed"
	it.Pos[0] = 9
	it.Tags[0] = "shared"
	grid[0].Qty = 7
	grid[1].Name = "changed"
	close(start)
	wg.Wait()
	sort.Strings(lines)
	for _, l := range lines {
		fmt.Println(l)
	}
}

func main() {
	run()
}
