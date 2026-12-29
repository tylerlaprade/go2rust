package main

import "fmt"

func main() {
	s := []string{"X"}
	s = append(s, s[0])
	s = append(s, s[0], s[1])
	fmt.Println(s[1], s[2], s[3])
}
