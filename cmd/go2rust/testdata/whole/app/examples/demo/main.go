package main

import (
	"runtime"

	"example.com/app"
)

func main() { println(app.Greeting("demo"), runtime.Version(), runtime.GOROOT()) }
