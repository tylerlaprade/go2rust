package main

import (
	"fmt"
)

type S struct{ X string }

func (a S) clone() string { return "z" }
func main()               { s := S{"a"}; t := s; fmt.Println(t.clone(), s.X) }
