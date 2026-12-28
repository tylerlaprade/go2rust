package main

import (
	"context"
	"fmt"
	"os"
	"strconv"
)

func once(i int) int {
	parent, stop := context.WithCancel(context.Background())
	defer stop()
	child, cancel := context.WithCancel(parent)
	cancel()
	if child.Err() != nil {
		return 1
	}
	return 0
}

func main() {
	n, _ := strconv.Atoi(os.Args[1])
	total := 0
	for i := range n {
		total += once(i)
	}
	fmt.Println(total)
}
