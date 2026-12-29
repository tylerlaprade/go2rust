package main

import (
	"fmt"
)

const s = "foo"

func get() string { return s }
func main()       { fmt.Println(s, get(), s+get()) }
