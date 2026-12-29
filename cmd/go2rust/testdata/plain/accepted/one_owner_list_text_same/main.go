package main

import "fmt"

func main() { s := []string{"a", "b"}; i := 1; s[i] += s[i] + s[0]; fmt.Println(s[1]) }
