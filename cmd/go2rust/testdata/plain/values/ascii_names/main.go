package main

import (
	"fmt"
	"os"
	"strings"
)

func greet(name string) string {
	return "Hello, " + strings.ToUpper(name) + "!"
}

func main() {
	names := []string{"Ada", "Grace"}
	for i, n := range names {
		fmt.Printf("%d %s\n", i, greet(n))
	}
	if len(os.Args) > 5 {
		os.Exit(1)
	}
}
