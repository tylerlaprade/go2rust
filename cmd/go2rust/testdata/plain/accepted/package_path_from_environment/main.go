package main

import (
	"fmt"
	"os"
)

var dir = os.Getenv("GO2RUST_NOT_SET")

func main() {
	if _, err := os.Lstat(dir); err != nil {
		fmt.Println("none")
	}
}
