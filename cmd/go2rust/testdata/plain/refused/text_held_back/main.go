package main

import "fmt"

func main() {
	fmt.Printf("working... ")
	s := 0
	for i := 0; i >= 0; i++ {
		s += i % 3
	}
	fmt.Println(s)
}
