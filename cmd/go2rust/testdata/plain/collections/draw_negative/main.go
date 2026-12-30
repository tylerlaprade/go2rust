package main

import (
	"fmt"
	"math/rand"
)

func draw(limit int) int { return rand.Intn(limit) }

func main() {
	fmt.Println(draw(-1))
}
