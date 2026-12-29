package main

import (
	"fmt"
)

type S struct{ X string }

func (t S) clone() S { return S{"bad"} }
func main()          { a := []S{{"ok"}}; v := a[0]; fmt.Println(v.X, a[0].X) }
