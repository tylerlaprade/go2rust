package main

import "fmt"

// cleanup panics while the call is already panicking, and recovers its own
// panic: the first panic goes on to the caller.
func cleanup() {
	defer func() {
		fmt.Println("cleanup recovered", recover())
	}()
	panic("cleanup failed")
}

func work() {
	defer cleanup()
	panic("work failed")
}

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	defer func() {
		fmt.Println("main recovered", recover())
	}()
	work()
	fmt.Println("not reached")
}
