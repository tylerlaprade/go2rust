package main

import (
	"fmt"
)

func main() {
	names := map[int]string{1: "old"}
	name := names[1]
	names[1] = "new"
	fmt.Println(name)
}
