// A goroutine whose deferred function literal takes len of a slice and a
// range variable over strings as arguments: they are the values at the
// defer statement.
package main

import "fmt"

func main() {
	done := make(chan []string)
	go func() {
		var log []string
		defer func() { done <- log }()
		for _, w := range []string{"x", "y"} {
			defer func(n int, s string) { log = append(log, fmt.Sprint(n, s)) }(len(log), w)
			log = append(log, w+w)
		}
	}()
	fmt.Println(<-done)
}
