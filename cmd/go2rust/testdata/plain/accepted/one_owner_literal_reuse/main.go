package main

import "fmt"

func main() {
	s := make([]string, 0, 999)
	s = append(s, "ab", "bc")
	s = append(s, s[0]+s[1], s[1]+s[0])
	fmt.Println(s[2], s[3])
}
