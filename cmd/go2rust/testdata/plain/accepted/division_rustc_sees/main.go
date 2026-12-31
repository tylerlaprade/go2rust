package main

import "fmt"

func share(whole uint8) uint8 {
	var parts uint8
	return whole / parts
}

func main() {
	fmt.Println("dividing")
	fmt.Println(share(9))
}
