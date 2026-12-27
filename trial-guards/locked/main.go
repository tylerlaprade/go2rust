package main

import (
	"fmt"
	"syscall"
)

func main() {
	fmt.Println(syscall.Mlockall(syscall.MCL_CURRENT | syscall.MCL_FUTURE))
	done := make(chan int)
	for i := range 100 {
		go func() { done <- i }()
	}
	sum := 0
	for range 100 {
		sum += <-done
	}
	fmt.Println(sum)
}
