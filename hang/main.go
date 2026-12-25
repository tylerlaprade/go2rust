package main

import "time"

func main() {
	c := make(chan int)
	go func() { <-c }()
	for {
		time.Sleep(time.Millisecond)
	}
}
