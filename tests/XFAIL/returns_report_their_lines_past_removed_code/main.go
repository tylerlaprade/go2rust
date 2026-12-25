package main

import (
	"fmt"
	"runtime"
)

func mark(name string) {
	_, _, line, _ := runtime.Caller(1)
	fmt.Println(name, line)
}

const never = false

func constantSwitch(x int) int {
	defer mark("constant switch")
	switch runtime.GOOS {
	case "plan9":
		for range x {
			defer mark("never")
		}
	}
	return x
}

func constantCase(x int) int {
	defer mark("constant case")
	switch {
	case never:
		for range x {
			defer mark("never")
		}
	}
	return x
}

func inlined(x int) int {
	defer mark("inlined constant")
	if off() {
		for range x {
			defer mark("never")
		}
	}
	return x
}

func off() bool { return false }

func local(x int) int {
	debug := false
	defer mark("local constant")
	if debug {
		for range x {
			defer mark("never")
		}
	}
	return x
}

func afterPanic(x int) (r int) {
	defer mark("after a switch that returns")
	switch x {
	case 1:
		return 1
	default:
		return 2
	}
	for range x {
		defer mark("never")
	}
	return 3
}

func afterForever(x int) int {
	defer mark("after an endless loop")
	for {
		return x
	}
	for range x {
		defer mark("never")
	}
	return 3
}

func afterSelect(x int) int {
	defer mark("after a select")
	select {
	default:
		return x
	}
	for range x {
		defer mark("never")
	}
	return 3
}

func breakOut(x int) int {
	defer mark("break before a defer")
	for range 2 {
		if x > 0 {
			break
		}
		defer mark("never")
	}
	return x
}

func shortCircuit(x int) int {
	defer mark("constant right side")
	if x > 1 && never {
		for range x {
			defer mark("never")
		}
	}
	return x
}

func main() {
	constantSwitch(1)
	constantCase(1)
	inlined(1)
	local(1)
	afterPanic(1)
	afterForever(1)
	afterSelect(1)
	breakOut(1)
	shortCircuit(1)
}
