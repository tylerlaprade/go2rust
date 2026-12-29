package main

import (
	"fmt"
)

const s = "a"

func echo() string { return s }
func main()        { fmt.Println(echo()) }
