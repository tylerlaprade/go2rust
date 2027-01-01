package main

import (
	"fmt"
	"os"
)

func main() {
	if err := os.MkdirAll("made/a//ü/.", 0700); err != nil {
		fmt.Println(err)
	}
	if err := os.MkdirAll("input/ü/b", 0755); err != nil {
		fmt.Println(err)
	}
	if err := os.MkdirAll("closed/c/d", 0755); err != nil {
		fmt.Println(err)
	}
}
