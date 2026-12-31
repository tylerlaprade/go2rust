package main

import (
	"fmt"
	"time"
)

const step = 2 * time.Millisecond

func main() {
	delay := step
	for i := 0; i < 3; i++ {
		time.Sleep(delay)
		delay *= 2
	}
	left := time.Millisecond - delay
	time.Sleep(left)
	fmt.Println(delay == 16*time.Millisecond, left < 0, int64(left))
}
