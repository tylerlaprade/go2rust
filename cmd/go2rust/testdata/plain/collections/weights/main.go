package main

import "fmt"

func weight(prices map[string]uint) uint {
	var sum uint
	for name, price := range prices {
		sum += uint(len(name)) * price
	}
	return sum
}

func main() {
	prices := map[string]uint{"dry": 5, "fresh": 4}
	seen := map[int]bool{}
	for round := 0; round < 3; round++ {
		_, present := seen[round]
		if !present {
			seen[round] = true
		}
		fmt.Println(weight(prices), prices["empty"], seen[round])
	}
	fmt.Println(weight(map[string]uint{}))
}
