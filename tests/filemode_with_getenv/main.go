package main

import (
	"fmt"
	"os"
)

func main() {
	fmt.Println(os.Getenv("") == "", os.ModeDir.Type() == os.ModeDir)
}
