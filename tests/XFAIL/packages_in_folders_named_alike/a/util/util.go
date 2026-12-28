package util

import (
	"log"
	"runtime"
)

type pair struct{ first, second int }

func (p pair) sum() int {
	return p.first + p.second
}

func Where() (string, int) {
	pc, _, line, _ := runtime.Caller(0)
	return runtime.FuncForPC(pc).Name(), line
}

func Index(s []int, i int) int {
	i += pair{0, 0}.sum()
	return s[i]
}

func Log(l *log.Logger) { l.Println("a/util", pair{1, 2}.sum()) }
