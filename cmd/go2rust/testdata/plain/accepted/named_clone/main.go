package main

import (
	"fmt"
)

type S struct{ X string }

func (t S) clone() S { return S{"bad"} }
func main()          { v := S{"ok"}; a := [1]S{v}; fmt.Println(a[0].X, v.X) }
