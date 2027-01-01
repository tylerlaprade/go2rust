package main

import (
	"fmt"
	"log"
	"strconv"
)

func half(text string) int {
	n, err := strconv.Atoi(text)
	if err != nil {
		log.Fatal(err)
	}
	return n / 2
}

func main() {
	log.SetFlags(0)
	defer fmt.Println("never printed")
	fmt.Println(half("12"))
	fmt.Print("next: ")
	fmt.Println(half("1x"))
}
