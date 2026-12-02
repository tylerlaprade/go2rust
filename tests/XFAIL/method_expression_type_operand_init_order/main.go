package main

import "fmt"

type G[T any] struct{}

func (G[T]) M(a int) int {
	fmt.Println("M", a)
	return a
}

// The type operand reads dep, so result is initialized after dep even
// though it is declared first.
var result = G[[len(dep)]byte].M(G[[2]byte]{}, 2)

var dep = makeDep()

func makeDep() [2]byte {
	fmt.Println("dep")
	return [2]byte{}
}

func main() {
	fmt.Println(result)
}
