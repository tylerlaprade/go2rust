package main

import (
	"fmt"
	"runtime"
	"strings"
)

func where(name string) {
	pc := make([]uintptr, 20)
	frames := runtime.CallersFrames(pc[:runtime.Callers(2, pc)])
	var lines []string
	for {
		frame, more := frames.Next()
		if function, ok := strings.CutPrefix(frame.Function, "main."); ok && function != "main" {
			lines = append(lines, fmt.Sprint(function, ":", frame.Line))
		}
		if !more {
			break
		}
	}
	fmt.Println(name, strings.Join(lines, " "))
}

func falls() {
	defer where("falls off the end")
}

func returns() int { defer where("returns"); return 1 }

func named() (n int) { defer func() { where("named result"); n++ }(); return n }

func looped(n int) int {
	for range 2 {
		defer where("deferred in a loop")
	}
	if n > 1 {
		return n
	}
	return 0
}

func rangesOverFunc(each func(func(int) bool)) int {
	for range 2 {
		defer where("returned from a range body")
	}
	for i := range each {
		if i > 0 {
			return i
		}
	}
	return 0
}

func panics(p *int) {
	defer where("panics")
	defer func() {
		recover()
	}()
	defer where("before the recovery")
	*p = 1
}

func goexits() int {
	defer where("exits")
	runtime.Goexit()
	return 1
}

func fails() {
	defer where("the deferred call panicked")
	panic("deferred")
}

func returnsToPanic() int {
	for range 2 {
		defer where("below a deferred panic")
	}
	for range 1 {
		defer fails()
	}
	return 1
}

func recovers() {
	defer func() {
		where("recovers")
		fmt.Println(recover())
	}()
	returnsToPanic()
}

func main() {
	falls()
	returns()
	named()
	looped(1)
	looped(2)
	rangesOverFunc(func(yield func(int) bool) {
		for i := range 3 {
			if !yield(i) {
				return
			}
		}
	})
	panics(nil)
	done := make(chan bool)
	go func() {
		defer close(done)
		goexits()
	}()
	<-done
	recovers()
}
