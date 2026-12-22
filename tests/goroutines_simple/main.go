package main

import (
	"fmt"
	"time"
)

func f(from string) {
	for i := 0; i < 3; i++ {
		fmt.Println(from, ":", i)
	}
}

func sleep(d time.Duration) {
	start := time.Now()
	time.Sleep(d)
	if slept := time.Since(start); slept < d {
		fmt.Println("slept only", slept, "of", d)
	}
}

func main() {
	f("direct")

	going := make(chan bool)
	finished := make(chan bool)

	go func() {
		sleep(50 * time.Millisecond)
		<-going
		f("goroutine")
		finished <- true
	}()

	go func(msg string) {
		sleep(10 * time.Millisecond)
		fmt.Println(msg)
		going <- true
	}("going")

	sleep(100 * time.Millisecond)
	<-finished
	fmt.Println("done")
}
