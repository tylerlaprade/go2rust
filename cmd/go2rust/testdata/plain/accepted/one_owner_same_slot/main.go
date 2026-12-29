package main

import "fmt"

func main() { s := []int{5}; s[0] += s[0]; fmt.Println(s[0]) }
