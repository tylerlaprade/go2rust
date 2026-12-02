package main

// make(chan T, n) with n negative, or too large for the channel's buffer,
// panics with makechan's error, which recover gives as an error value.

import (
	"fmt"
	"strings"
)

type T chan int

func shouldPanic(str string, f func()) {
	defer func() {
		err := recover()
		if err == nil {
			panic("did not panic")
		}
		s := err.(error).Error()
		fmt.Println(strings.Contains(s, str), s)
	}()
	f()
}

func main() {
	n := -1
	shouldPanic("makechan: size out of range", func() { _ = make(T, n) })
	shouldPanic("makechan: size out of range", func() { _ = make(chan string, int64(n)) })
	var big int64 = 1 << 59
	shouldPanic("makechan: size out of range", func() { _ = make(T, int(big)) })
	k := 3
	c := make(chan int, k)
	c <- 1
	fmt.Println(len(c), cap(c))
}
