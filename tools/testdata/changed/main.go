package main

import (
	"fmt"
	"os"
	"runtime"
	"runtime/debug"
)

func here() {
	_, _, line, ok := runtime.Caller(0)
	fmt.Println("here", line, ok)
}

func trace(xs []int) {
	defer func() {
		recover()
		debug.PrintStack()
	}()
	fmt.Println(xs[len(os.Args)+4])
}

func main() {
	elsewhere()
	here()
	trace(nil)
}
