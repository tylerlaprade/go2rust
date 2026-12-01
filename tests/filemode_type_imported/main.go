package main

import (
	"fmt"

	"example.com/filemodefixture/mode"
)

func main() {
	fmt.Println(mode.IsLink(1<<27 | 0600), mode.IsLink(0755))
}
