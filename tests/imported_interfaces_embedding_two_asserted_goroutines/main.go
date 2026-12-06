package main

import (
	"fmt"

	"example.com/embedtwoassertedgo/inv"
	"example.com/embedtwoassertedgo/shapes"
)

func main() {
	items := []shapes.Item{
		shapes.Box{Label: "small", Width: 2, Cost: 5},
		shapes.Bag{Label: "tote"},
		shapes.Box{Label: "large", Width: 4, Cost: 12},
	}
	totals := make(chan int)
	go func() { totals <- inv.Total(items) }()
	fmt.Println("total:", <-totals)
	kinds := make(chan string, len(items))
	for _, it := range items {
		go func(it shapes.Item) { kinds <- inv.Kind(it) }(it)
		fmt.Println(<-kinds)
	}
}
