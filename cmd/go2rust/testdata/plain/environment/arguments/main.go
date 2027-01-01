package main

import (
	"fmt"
	"os"
)

func main() {
	dir := os.Args[1]
	if err := os.MkdirAll(dir, 0755); err != nil {
		fmt.Println("no folder")
	}
	if err := os.MkdirAll(os.Args[1], 0711); err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println("made")
}
