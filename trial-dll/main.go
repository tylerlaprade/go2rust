package main

import (
	"fmt"
	"os"
	"syscall"
)

func call(name string) {
	r, _, _ := syscall.NewLazyDLL(os.Args[1]).NewProc(name).Call(0)
	fmt.Printf("%s returned %#x\n", name, r)
}

func main() {
	if os.Args[3] == "main" {
		call(os.Args[2])
		return
	}
	done := make(chan bool)
	go func() {
		defer close(done)
		call(os.Args[2])
	}()
	<-done
}
