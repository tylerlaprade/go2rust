package main

import (
	"fmt"
)

type P struct{ name string }

func main() {
	p := P{"ab"}
	for _, c := range p.name {
		p.name = "zz"
		fmt.Println(c, p.name)
	}
}
