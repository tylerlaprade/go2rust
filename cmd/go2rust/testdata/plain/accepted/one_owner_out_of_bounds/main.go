package main

import "fmt"

func main() {
	s := []int{1}
	i := 2
	j := 3
	fmt.Println("before")
	s[i] = s[j]
	fmt.Println(s[0])
}
