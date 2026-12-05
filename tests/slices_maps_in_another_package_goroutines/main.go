package main

import (
	"fmt"
	"sync"

	"example.com/slicesmapspkggo/inventory"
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
	results := make([]string, 3)
	var wg sync.WaitGroup
	for i, qtys := range [][]int{{4, 9, 2, 9}, nil, {7}} {
		wg.Add(1)
		go func() {
			defer wg.Done()
			at, m := inventory.Largest(qtys)
			results[i] = fmt.Sprint(at, m)
		}()
	}
	wg.Wait()
	fmt.Println(results)
	fmt.Println(inventory.Has(s.Names(), "fig"), inventory.Has(s.Names(), "kiwi"))
}
