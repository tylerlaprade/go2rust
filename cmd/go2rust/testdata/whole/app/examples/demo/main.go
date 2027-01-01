package main

import (
	"runtime"

	"example.com/app"
)

func main() {
	println(app.Greeting(name()), runtime.Version(), runtime.GOROOT())
	printWrapped()
}

func name() (demo string) {
	demo = "demo"
	return demo
}
