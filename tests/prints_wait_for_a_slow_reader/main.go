package main

import (
	"fmt"

	"test/slow"
)

func main() {
	fmt.Println("lines read once every goroutine was printing:", slow.LinesFrom(5000))
}
