package main

import (
	"fmt"
	"runtime"
	"strings"
)

func who() {
	pcs := make([]uintptr, 20)
	frames := runtime.CallersFrames(pcs[:runtime.Callers(2, pcs)])
	for {
		f, more := frames.Next()
		if strings.HasPrefix(f.Function, "main.") {
			fmt.Printf(" %s:%d", f.Function[5:], f.Line)
		}
		if !more {
			break
		}
	}
	fmt.Println()
}

func returning(n int) {
	defer func() {
		who()
		if n > 0 {
			returning(n - 1)
		}
	}()
}

func panicking(n int) {
	defer func() {
		who()
		if n > 0 {
			panicking(n - 1)
		}
		recover()
	}()
	panic(n)
}

func main() {
	returning(1)
	panicking(1)
}
