package main

import (
	"fmt"
	"os"
)

func main() {
	f := os.ModeDir.Perm
	g := (os.ModeSymlink).Type
	fmt.Println(f() == 0, g() == os.ModeSymlink, (os.ModeDir).IsDir())
}
