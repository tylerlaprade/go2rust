package main

import "fmt"

func main() { type Count uint8; n := Count(2); s := make([]int, n); fmt.Println(len(s)) }
