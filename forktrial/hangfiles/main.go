package main

import (
	"fmt"
	"os"
	"os/exec"
	"sync"
	"sync/atomic"
)

func main() {
	var workers, allocating sync.WaitGroup
	var stop atomic.Bool
	for range 4 {
		allocating.Go(func() {
			var kept [][]byte
			for i := 0; !stop.Load(); i++ {
				kept = append(kept, make([]byte, 64+i%4000))
				if len(kept) > 500 {
					kept = nil
				}
			}
		})
	}
	for range 4 {
		workers.Go(func() {
			for range 200 {
				cmd := exec.Command("/bin/echo", "hi")
				for range 100 {
					cmd.ExtraFiles = append(cmd.ExtraFiles, os.Stderr)
				}
				if out, err := cmd.CombinedOutput(); err != nil || string(out) != "hi\n" {
					panic(fmt.Sprintf("%q %v", out, err))
				}
			}
		})
	}
	workers.Wait()
	stop.Store(true)
	allocating.Wait()
	fmt.Println("done")
}
