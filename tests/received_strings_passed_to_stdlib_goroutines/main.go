package main

// A string received from a channel is passed straight to fmt.Sscan,
// strings.ToUpper and the rest.

import (
	"fmt"
	"strings"
)

func main() {
	ch := make(chan string, 2)
	ch <- "12 ab"
	ch <- "7"
	var v int
	var w string
	n, err := fmt.Sscan(<-ch, &v, &w)
	fmt.Println(n, err, v, w)
	fmt.Sscan(<-ch, &v)
	fmt.Println(v)
	src := []string{"3 4"}
	var a, b int
	fmt.Sscanf(src[0], "%d %d", &a, &b)
	fmt.Println(a + b)
}

func init() {
	ch := make(chan string)
	go func() {
		for _, s := range []string{"Go", "a,b", "x"} {
			ch <- s
		}
	}()
	fmt.Println(strings.ToUpper(<-ch), strings.Split(<-ch, ","), strings.Repeat(<-ch, 2))
}
