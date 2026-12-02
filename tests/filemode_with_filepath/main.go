package main

import (
	"fmt"
	"os"
	"path/filepath"
)

func main() {
	ok, err := filepath.Match("*.go", "main.go")
	fmt.Println(ok, err == nil, os.ModeDir.IsDir())
}
