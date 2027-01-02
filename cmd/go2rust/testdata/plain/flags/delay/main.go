package main

import (
	"flag"
	"fmt"
	"time"
)

func main() {
	delay := flag.Duration("delay", 250*time.Millisecond, "pause between frames")
	flag.Parse()
	fmt.Println(int64(*delay))
}
