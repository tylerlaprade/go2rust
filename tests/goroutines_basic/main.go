package main

import (
	"fmt"
	"time"
)

func sayHello(name string) {
	for i := 0; i < 3; i++ {
		fmt.Printf("Hello %s! (%d)\n", name, i+1)
	}
}

func counter(start int) {
	for i := start; i < start+5; i++ {
		fmt.Printf("Count: %d\n", i)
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
	fmt.Println("Starting goroutines...")

	anonymous := make(chan bool)
	alice := make(chan bool)
	bob := make(chan bool)
	counted := make(chan bool)

	go func() {
		fmt.Println("Anonymous goroutine running")
		fmt.Println("Anonymous goroutine done")
		anonymous <- true
	}()

	go func() {
		sleep(50 * time.Millisecond)
		<-anonymous
		sayHello("Alice")
		alice <- true
	}()

	go func() {
		sleep(100 * time.Millisecond)
		<-alice
		sayHello("Bob")
		bob <- true
	}()

	go func() {
		sleep(150 * time.Millisecond)
		<-bob
		counter(10)
		counted <- true
	}()

	sleep(200 * time.Millisecond)
	<-counted
	fmt.Println("Main function ending")
}
