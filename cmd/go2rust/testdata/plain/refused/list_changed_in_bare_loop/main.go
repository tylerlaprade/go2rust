package main

import "fmt"

func main() {
	s := []int{3, 4}
	for range s {
		s[0]++
	}
	fmt.Println(s[0])
}
