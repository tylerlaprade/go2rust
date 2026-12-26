package main

import "errors"

func main() {
	println(errors.Unwrap(errors.New("plain")) == nil)
}
