package main

import "fmt"

func main() { s := []Word{"ab"}; s[0] += "!"; fmt.Println(string(s[0])) }

type Word string
