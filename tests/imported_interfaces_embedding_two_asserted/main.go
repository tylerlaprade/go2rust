package main

import (
	"fmt"

	"example.com/embedtwoasserted/inv"
	"example.com/embedtwoasserted/shapes"
)

func main() {
	items := []shapes.Item{
		shapes.Box{Label: "small", Width: 2, Cost: 5},
		shapes.Bag{Label: "tote"},
		shapes.Box{Label: "large", Width: 4, Cost: 12},
	}
	fmt.Println("total:", inv.Total(items))
	for _, it := range items {
		fmt.Println(inv.Kind(it))
	}
}
