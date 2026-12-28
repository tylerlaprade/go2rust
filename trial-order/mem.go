package main

import (
	"fmt"
	"os"
	"sync"
	"time"
)

var stop bool

func waiting(n int) {
	var started, ended sync.WaitGroup
	hold := make(chan bool)
	started.Add(n)
	for range n {
		ended.Go(func() { started.Done(); <-hold })
	}
	started.Wait()
	fmt.Println("PEAK")
	time.Sleep(500 * time.Millisecond)
	close(hold)
	ended.Wait()
}

func main() {
	waiting(100000)
	fmt.Println("REST")
	if os.Args[1] == "busy" {
		go func() {
			for start := time.Now(); time.Since(start) < 150*time.Second; {
			}
		}()
	}
	time.Sleep(150 * time.Second)
}
