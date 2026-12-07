// A goroutine calls a function whose inner block shadows its named result
// err and returns from there: the deferred call sees the returned error.
package main

import (
	"fmt"
	"strconv"
)

func parse(s string) (n int, err error) {
	defer func() {
		if err != nil {
			err = fmt.Errorf("parse %q: %w", s, err)
		}
	}()
	if s != "" {
		n, err := strconv.Atoi(s)
		return n, err
	}
	return 0, nil
}

func main() {
	done := make(chan string)
	go func() {
		n, err := parse("x1")
		m, err2 := parse("42")
		done <- fmt.Sprint(n, err, m, err2)
	}()
	fmt.Println(<-done)
}
