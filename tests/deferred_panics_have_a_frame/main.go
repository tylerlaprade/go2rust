package main

import (
	"fmt"
	"runtime"
	"runtime/debug"
	"strings"
)

func calls() {
	pcs := make([]uintptr, 40)
	frames := runtime.CallersFrames(pcs[:runtime.Callers(3, pcs)])
	for {
		frame, more := frames.Next()
		if frame.Function == "runtime.main" {
			break
		}
		if !strings.HasPrefix(frame.Function, "runtime.") {
			fmt.Println(" ", frame.Function, frame.Line)
		}
		if !more {
			break
		}
	}
}

func recovers() {
	calls()
	fmt.Println(recover())
}

type counter struct{ n int }

func (c *counter) add()        { c.n++ }
func nothing()                 {}
func takes(int)                {}
func returns() int             { return 0 }
func instantiated[T any]()     {}
func repeats(f func(int) bool) { f(1) }

func first() {
	defer recovers()
	defer panic("first")
}

func afterOthers(c *counter, f func(), g func(int), ch chan int, m map[int]int, s fmt.Stringer) {
	defer recovers()
	defer nothing()
	defer func() {}()
	defer f()
	defer takes(1)
	defer returns()
	defer c.add()
	defer g(1)
	defer close(ch)
	defer delete(m, 1)
	defer instantiated[int]()
	defer s.String()
	go nothing()
	go takes(2)
	defer panic("after others")
}

func inside() {
	defer recovers()
	func() {
		defer takes(1)
		defer panic("in a literal")
	}()
}

func generic[T any](v T) {
	defer recovers()
	defer instantiated[T]()
	defer panic(v)
}

func (c counter) method() {
	defer recovers()
	defer panic(c.n)
}

func twice() {
	defer recovers()
	defer panic("second")
	defer panic("the first of two")
}

func inARange() {
	defer recovers()
	for range repeats {
		defer panic("in a range")
	}
}

func overLines() {
	defer recovers()
	defer panic(
		"over lines",
	)
}

func written() {
	defer func() {
		for line := range strings.Lines(string(debug.Stack())) {
			if strings.Contains(line, "deferwrap") {
				fmt.Print(line)
			}
		}
		fmt.Println(recover())
	}()
	defer panic("written")
}

type name struct{}

func (name) String() string { return "" }

func main() {
	first()
	afterOthers(&counter{}, func() {}, func(int) {}, make(chan int), map[int]int{}, name{})
	inside()
	generic("generic")
	counter{3}.method()
	twice()
	inARange()
	overLines()
	written()
}
