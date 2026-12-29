package main

import "fmt"

func main() { s := []int{1, 2}; s[s[0]] += 7; fmt.Println(s[1]) }
