package main

import (
	"fmt"
)

type A int

func (a A) String() string { return "hello" }
func main()                { fmt.Println(A(3)) }
