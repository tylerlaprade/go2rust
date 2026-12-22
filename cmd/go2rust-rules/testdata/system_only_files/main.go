package main

import (
	"fmt"
	"runtime"
	"strings"
)

func main() {
	fmt.Println(strings.EqualFold(system(), runtime.GOOS), processor() == runtime.GOARCH)
}
