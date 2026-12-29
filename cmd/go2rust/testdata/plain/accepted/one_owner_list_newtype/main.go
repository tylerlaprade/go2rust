package main

import "fmt"

func main() { s := []Price{8}; s[0] += 2; fmt.Println(int(s[0])) }

type Price int
