package main

import "fmt"

func main() {
	for i := range 3 {
		var s []int
		s = append(s, i)
		fmt.Println(len(s), s[0])
	}
}
