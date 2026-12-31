package main

import (
	"fmt"
)

type String struct{ X int }

func main() { x := String{4}; s := ""; fmt.Println(x.X, s) }
