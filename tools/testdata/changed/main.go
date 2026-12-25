package main

import (
	"fmt"
	"os"
	"runtime"
)

func here() {
	_, _, line, ok := runtime.Caller(0)
	fmt.Println("here", line, ok)
}

func crash(xs []int) {
	fmt.Println(xs[len(os.Args)+4])
}

func main() {
	elsewhere()
	here()
	crash(nil)
}
