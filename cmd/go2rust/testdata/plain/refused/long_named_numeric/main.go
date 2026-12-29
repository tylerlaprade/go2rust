package main

import (
	"fmt"
)

type Byte uint8

func main() { var a [33]Byte; fmt.Println(int(a[32])) }
