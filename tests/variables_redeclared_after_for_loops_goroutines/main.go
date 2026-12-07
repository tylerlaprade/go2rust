// A goroutine whose for loop declares a variable, line, err := ..., and
// declares another of the same name after the loop: each is a variable of
// its own type.
package main

import (
	"bufio"
	"fmt"
	"strings"
)

func main() {
	done := make(chan string)
	go func() {
		rd := bufio.NewReader(strings.NewReader("a\nb\n"))
		count := 0
		for {
			line, err := rd.ReadString('\n')
			if err != nil {
				break
			}
			count += len(line)
		}
		line := strings.NewReader("tail")
		done <- fmt.Sprint(count, " ", line.Len())
	}()
	fmt.Println(<-done)
}
