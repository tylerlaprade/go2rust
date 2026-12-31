package main

import "fmt"

func main() {
	var whole int
	var small int8
	var ratio float64
	var sure bool
	var text string
	count, err := fmt.Scan(&whole, &small)
	fmt.Println(count, err, whole, small)
	_, problem := fmt.Scanln(&ratio, &sure, &text)
	fmt.Println(ratio > 1.5, sure, text)
	if problem != nil {
		fmt.Println("line:", problem)
	}
}
