package main

import (
	"fmt"
	"os"
	"strconv"
)

type request struct {
	id    int
	reply chan int
}

func once(i int) int {
	r := &request{i, make(chan int)}
	go func() { r.reply <- r.id & 1 }()
	return <-r.reply
}

func main() {
	n, _ := strconv.Atoi(os.Args[1])
	total := 0
	for i := range n {
		total += once(i)
	}
	fmt.Println(total)
}
