package main

import "fmt"

var blocked = map[string]bool{}

func main() {
	_, ok := blocked["x"]
	fmt.Println(ok)
}
