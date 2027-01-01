package conf

import "fmt"

type spot struct{ x, y int }

func at(n int) spot { return spot{n, n} }

var here = at(3)

func Show() { fmt.Println(here.x) }
