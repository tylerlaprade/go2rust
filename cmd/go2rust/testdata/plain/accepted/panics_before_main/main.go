package main

import "fmt"

var (
	names = []string{"a"}
	at    = 3
	found = names[at]
)

func main() {
	fmt.Println("main", found)
}
