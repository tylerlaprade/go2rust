package main

import (
	"fmt"
)

type String struct{ X int }

func main() { s := "ab"; v := String{3}; fmt.Println(s, v.X) }
