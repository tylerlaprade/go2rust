package main

import (
	"fmt"
	"os"
	"strings"
)

func main() {
	if len(os.Args) != 2 {
		return
	}
	data, err := os.ReadFile(os.Args[1])
	if err != nil {
		return
	}
	for _, line := range strings.SplitAfter(string(data), "\n") {
		fmt.Print("[", line, "]")
	}
}
