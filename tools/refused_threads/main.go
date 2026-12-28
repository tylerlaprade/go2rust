package main

import (
	"fmt"
	"os"
	"runtime"
	"runtime/debug"
	"sync"
	"time"
)

func main() {
	fmt.Println("started")
	if len(os.Args) > 1 {
		fmt.Println("limit was", debug.SetMaxThreads(20))
	}
	var locked sync.WaitGroup
	for range 400 {
		locked.Add(1)
		go func() {
			runtime.LockOSThread()
			locked.Done()
			time.Sleep(time.Hour)
		}()
	}
	locked.Wait()
	fmt.Println("all locked")
}
