package main

import (
	"fmt"
	"runtime"
)

// Values received from a buffered channel are not kept alive by it.
func main() {
	c := make(chan []byte, 10)
	done := make(chan bool)
	go func() {
		for range 10 {
			c <- make([]byte, 1<<20)
		}
		done <- true
	}()
	<-done
	go func() {
		n := 0
		for range 10 {
			n += len(<-c)
		}
		fmt.Println("received", n)
		done <- true
	}()
	<-done
	runtime.GC()
	var st runtime.MemStats
	runtime.ReadMemStats(&st)
	fmt.Println("over 5MB live:", st.HeapAlloc > 5<<20)
	runtime.KeepAlive(c)
}
