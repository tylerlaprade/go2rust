package main

import (
	"fmt"
	"os"
	"os/exec"
	"sync"
)

func main() {
	if len(os.Args) > 1 {
		fmt.Println("child", os.Args[1])
		return
	}
	self, err := os.Executable()
	if err != nil {
		panic(err)
	}
	var workers sync.WaitGroup
	for worker := range 4 {
		workers.Go(func() {
			for i := range 200 {
				name := fmt.Sprint(worker, i)
				out, err := exec.Command(self, name).CombinedOutput()
				if err != nil || string(out) != "child "+name+"\n" {
					panic(fmt.Sprintf("%q %v", out, err))
				}
			}
		})
	}
	workers.Wait()
	fmt.Println("done")
}
