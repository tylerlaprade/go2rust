package main

import (
	"fmt"
	"log"
)

func stock(name string, left int) int {
	message := "none"
	if left == 0 {
		log.Panicf("%s has %d left", name, left)
	}
	return left + len(message)
}

func main() {
	log.SetPrefix("stock: ")
	log.SetFlags(0)
	defer fmt.Println("still printed")
	fmt.Println(stock("tea", 2))
	fmt.Println(stock("milk", 0))
}
