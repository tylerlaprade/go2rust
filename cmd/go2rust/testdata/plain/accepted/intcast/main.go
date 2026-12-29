package main

import (
	"fmt"
)

func main() {
	for _, i := range [5]int64{-1, 256, 1 << 32, 1 << 62, -1 << 63} {
		fmt.Println(int8(i), uint32(i), uint64(i), float64(i) > 0, float32(i) == float32(256))
	}
}
