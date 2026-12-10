package main

import (
	"fmt"
	"time"
)

// A timer that fired or was stopped, and then freed, must not fire a
// later timer that the allocator put at its address.

func main() {
	d := make(chan struct{})
	time.AfterFunc(5*time.Millisecond, func() { close(d) })
	select {
	case <-d:
		fmt.Println("closed")
	case <-time.After(time.Second):
		fmt.Println("timeout")
	}
	for i := 0; i < 20; i++ {
		t := time.NewTimer(time.Millisecond)
		t.Stop()
	}
	late := time.NewTimer(200 * time.Millisecond)
	start := time.Now()
	<-late.C
	fmt.Println(time.Since(start) >= 200*time.Millisecond)
}
