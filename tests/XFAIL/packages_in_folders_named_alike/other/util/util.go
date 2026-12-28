package util

import (
	"log"
	"runtime"
)

const (
	First = iota + 1
	Second
	Third
)

func Log(l *log.Logger) {
	total := 0
	for _, n := range []int{First, Second, Third} {
		total += n
	}
	l.Println("the other module's total is", total)
}

func Where() (string, int) {
	pc, _, line, _ := runtime.Caller(0)
	return runtime.FuncForPC(pc).Name(), line
}

func Index(s []int, i int) int {
	last := len(s) - 1
	if i > last {
		i = last + 1
	}
	return s[i]
}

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
