package main

import (
	"fmt"
)

type S struct{ _ int }

func main() { fmt.Println(S{1} == S{2}) }
