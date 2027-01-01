package main

import (
	"fmt"
	"math/rand/v2"
	"os"
	"os/exec"
)

func main() {
	if len(os.Args) > 1 {
		fmt.Print(rand.Uint64())
		return
	}
	self, err := os.Executable()
	if err != nil {
		panic(err)
	}
	first, err := exec.Command(self, "draw").Output()
	if err != nil {
		panic(err)
	}
	second, err := exec.Command(self, "draw").Output()
	if err != nil {
		panic(err)
	}
	fmt.Println("two runs draw the same number:", string(first) == string(second))
}
