package main

import "fmt"

func main() { s := []string{"x", "y"}; s[0] += s[1]; fmt.Println(s[0], s[1]) }
