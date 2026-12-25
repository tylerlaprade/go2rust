package main

import "runtime"

func where() {
	_, _, line, _ := runtime.Caller(1)
	println(line)
}

func explicit() {
	defer where()
	return
}

func falls() {
	defer where()
}

func value(b bool) int {
	defer where()
	if b {
		return 1
	}
	return 2
}

func looped() {
	for range 2 {
		defer where()
	}
	return
}

func main() {
	explicit()
	falls()
	value(true)
	value(false)
	looped()
	func() {
		defer where()
		return
	}()
}
