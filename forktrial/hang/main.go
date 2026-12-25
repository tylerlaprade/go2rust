package main

import (
	"fmt"
	"os/exec"
	"sync"
)

func main() {
	var workers sync.WaitGroup
	for range 4 {
		workers.Go(func() {
			for range 200 {
				if out, err := exec.Command("/bin/echo", "hi").CombinedOutput(); err != nil || string(out) != "hi\n" {
					panic(fmt.Sprintf("%q %v", out, err))
				}
			}
		})
	}
	workers.Wait()
	fmt.Println("done")
}
