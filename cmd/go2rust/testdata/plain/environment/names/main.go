package main

import (
	"fmt"
	"os"
)

func main() {
	for _, name := range []string{"TEXT", "", "EQUALS", "EQUALS=ONE", "=", "MISSING", "text", "EMPTY", "ZERO\x00"} {
		value := os.Getenv(name)
		fmt.Println(len(name), value, value == "")
	}
}
