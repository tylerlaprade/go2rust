package main

import "fmt"

func main() { s := []int{1, 2}; s[len(s)-1] = 7; fmt.Println(s[1]) }
