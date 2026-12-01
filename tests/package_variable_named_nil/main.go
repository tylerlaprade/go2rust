// A package-level variable named nil shadows the predeclared nil in the
// whole package, and its initializer runs as any other's does (#488).
package main

import "fmt"

var calls int

func bump() int {
	calls++
	return 7
}

var nil = bump()

func main() {
	nil++
	fmt.Println(nil, calls)
}
