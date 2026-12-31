package main

import (
	"fmt"
)

func first(words []string) string {
	return words[0]
}

func main() {
	words := []string{"old", "b"}
	word := first(words)
	words[0] = "new"
	fmt.Println(word)
}
