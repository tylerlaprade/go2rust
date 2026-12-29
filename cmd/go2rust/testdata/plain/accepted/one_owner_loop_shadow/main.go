package main

import "fmt"

func main() {
	s := []int{1, 2}
	for _, v := range s {
		s := []int{v}
		s = append(s, s[0])
		fmt.Println(s[1])
	}
	fmt.Println(len(s))
}
