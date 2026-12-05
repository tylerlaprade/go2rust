package main

import (
	"fmt"

	"example.com/slicesmapspkg/inventory"
)

func main() {
	s := inventory.Stock{
		"pear":  {"pear", 2, 0.5},
		"apple": {"apple", 5, 0.25},
		"fig":   {"fig", 1, 3},
	}
	fmt.Println(s.Names(), s.Report())
	for _, it := range s.ByValue() {
		fmt.Printf("%s:%.2f ", it.Name, float64(it.Qty)*it.Price)
	}
	fmt.Println()
	r := s.Restock(3)
	fmt.Println(r.Report(), "|", s.Report())
	fmt.Println(inventory.Largest([]int{4, 9, 2, 9}))
	fmt.Println(inventory.Largest(nil))
	fmt.Println(inventory.Has(s.Names(), "fig"), inventory.Has(s.Names(), "kiwi"))
}
