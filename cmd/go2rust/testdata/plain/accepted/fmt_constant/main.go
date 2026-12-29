package main

import (
	"fmt"
)

const format = "<<<%05d>>>"

func main() { s := fmt.Sprintf(format, -42); fmt.Println(s) }
