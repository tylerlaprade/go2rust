package main

import "fmt"

// An array of interface values starts with every element nil, and prints
// each element as fmt prints an interface value.

type I0 interface{}

func main() {
	var ia [3]I0
	var ja [2]any
	ia[1] = 5
	ja[0] = "x"
	fmt.Println(ia, ja, ia[0] == nil, ia[1], len(ia))
	big := [40]any{}
	big[39] = true
	fmt.Println(big[0] == nil, big[39])
}
