package main

import (
	"fmt"
	"os"
	"strconv"
)

type item struct {
	value      int
	prev, next *item
}

type list struct{ head, tail *item }

func (l *list) push(v int) {
	e := &item{value: v, prev: l.tail}
	if l.tail == nil {
		l.head = e
	} else {
		l.tail.next = e
	}
	l.tail = e
}

func once(i int) int {
	var l list
	for j := range 100 {
		l.push(i + j)
	}
	sum := 0
	for e := l.tail; e != nil; e = e.prev {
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
