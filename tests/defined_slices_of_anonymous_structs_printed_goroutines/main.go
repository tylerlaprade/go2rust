// A goroutine that prints a defined slice of an anonymous struct type.
package main

import "fmt"

type Pairs []struct {
	K string
	V int
}

func main() {
	done := make(chan string)
	go func() {
		ps := Pairs{{"a", 1}, {"b", 2}}
		done <- fmt.Sprintf("%v %+v", ps, ps)
	}()
	fmt.Println(<-done)
}
