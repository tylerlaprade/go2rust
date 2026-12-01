package main

import (
	"fmt"

	"example.com/localscalars/dep"
)

func main() {
	fmt.Println(dep.Weight())
	fmt.Println(dep.Label())
	fmt.Println(dep.Ratio())
	fmt.Println(dep.Flag())
}
