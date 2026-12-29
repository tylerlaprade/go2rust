package main

import (
	"fmt"
)

const s = "a"

func echo(t string) { fmt.Println(t) }
func main()         { echo(s) }
