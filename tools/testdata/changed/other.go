package main

import (
	"fmt"
	"runtime"
)

func report(done chan bool) {
	_, _, line, ok := runtime.Caller(0)
	fmt.Println("elsewhere", line, ok)
	done <- true
}

func elsewhere() {
	done := make(chan bool)
	go report(done)
	<-done
}
