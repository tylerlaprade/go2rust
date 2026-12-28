package util

import (
	"log"
	"runtime"
)

func Index(s []int, i int) int {
	if i < 0 {
		i = 0
	}
	return s[i]
}

func Where() (string, int) {
	for i := range 3 {
		if i == 2 {
			pc, _, line, _ := runtime.Caller(0)
			return runtime.FuncForPC(pc).Name(), line
		}
	}
	return "", 0
}

func Log(l *log.Logger) {
	for i := range 2 {
		l.Println("b/util", i)
	}
}
