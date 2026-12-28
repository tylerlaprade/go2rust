package main

import (
	"fmt"
	"os"
	"strconv"
)

type button struct {
	clicks  int
	onClick func()
}

func newButton() *button {
	b := &button{}
	b.onClick = func() { b.clicks++ }
	return b
}

func once(i int) int {
	b := newButton()
	b.onClick()
	return b.clicks
}

func main() {
	n, _ := strconv.Atoi(os.Args[1])
	total := 0
	for i := range n {
		total += once(i)
	}
	fmt.Println(total)
}
