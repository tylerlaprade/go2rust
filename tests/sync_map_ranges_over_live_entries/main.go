package main

import (
	"fmt"
	"math"
	"sync"
)

func main() {
	var m sync.Map
	for i := range 16 {
		m.Store(i, true)
	}
	visited := 0
	m.Range(func(k, v any) bool {
		visited++
		for i := range 16 {
			if i != k {
				m.Delete(i)
			}
		}
		return true
	})
	fmt.Println("visited", visited)
	m.Clear()
	m.Store(math.NaN(), 7)
	m.Range(func(k, v any) bool {
		fmt.Println(math.IsNaN(k.(float64)), v)
		return true
	})
}
