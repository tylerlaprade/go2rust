package main

import (
	_ "crypto/sha256"
	"fmt"
	"go/build"
	_ "image/gif"
	_ "main/asks"
	_ "main/b"
	_ "main/c"
	_ "main/d-e"
	_ "main/d.f"
	_ "main/early"
	_ "main/early_too"
	_ "main/sets_gopath"
	"main/starts"
)

func main() {
	for _, name := range starts.Names {
		fmt.Println(name, "starts")
	}
	fmt.Println("GOPATH:", build.Default.GOPATH)
}
