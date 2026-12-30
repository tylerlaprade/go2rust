package main

import (
	"fmt"
	"os"
	"strings"
)

func main() {
	if len(os.Args) != 2 {
		os.Exit(2)
	}
	data, err := os.ReadFile(os.Args[1])
	if err != nil {
		os.Exit(1)
	}
	prefix := "> "
	for _, line := range strings.SplitAfter(string(data), "\n") {
		if len(line) > 0 {
			fmt.Print(prefix, line)
		}
	}
}
