package main

import "fmt"

func main() {
	s := [][2]string{{"X", "Y"}}
	s = append(s, s[0])
	s[0] = [2]string{"a", "b"}
	fmt.Println(s[1][0], s[0][0])
}
