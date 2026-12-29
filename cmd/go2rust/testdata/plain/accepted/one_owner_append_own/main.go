package main

import "fmt"

func main() {
	s := []int{2}
	s = append(s, s[0])
	s = append(s, s[0], len(s))
	fmt.Println(s[1], s[2], s[3])
}
