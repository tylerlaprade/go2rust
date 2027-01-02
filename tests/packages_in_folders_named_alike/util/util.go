package util

import (
	"log"
	"runtime"
)

func Where() (string, int) {
	pc, _, line, _ := runtime.Caller(0)
	return runtime.FuncForPC(pc).Name(), line
}

func Index(s []int, i int) int { return s[i] }

func Log(l *log.Logger) { l.Println("util") }

func caller() (string, int) {
	pc, _, line, _ := runtime.Caller(1)
	return runtime.FuncForPC(pc).Name(), line
}

func Closure() func() (string, int) {
	return func() (string, int) { return caller() }
}

func Generic[E any](e E) (string, int) { return caller() }

func Go() string {
	started := make(chan string)
	go func() {
		name, _ := caller()
		started <- name
	}()
	return <-started
}
