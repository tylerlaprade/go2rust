package main

import (
	"fmt"
	"os"
	"strconv"
)

type item struct {
	value int
	next  *item
}

func once(i int) int {
	var head *item
	for j := range 100 {
		head = &item{i + j, head}
	}
	sum := 0
	for e := head; e != nil; e = e.next {
		sum += e.value & 1
	}
	return sum
}

func main() {
	n, _ := strconv.Atoi(os.Args[1])
	total := 0
	for i := range n {
		total += once(i)
	}
	fmt.Println(total)
}
