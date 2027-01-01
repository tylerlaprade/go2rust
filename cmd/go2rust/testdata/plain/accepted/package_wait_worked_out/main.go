package main

import (
	"fmt"
	"time"
)

const step = 10 * time.Millisecond

var pause = 2 * step

func main() {
	time.Sleep(pause)
	fmt.Println("done")
}
