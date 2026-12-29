package main

import "fmt"

func main() {
	s := []int{3}
	s = append(s, len(s), len(s)+1)
	s[1] += s[2]
	fmt.Println(s[0], s[1], s[2])
}
