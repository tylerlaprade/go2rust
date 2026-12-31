package main

import (
	"fmt"
)

func main() {
	words := []string{"old"}
	seen := map[string]int{}
	seen[words[0]]++
	words[0] = "new"
	fmt.Println(seen["old"], seen["new"])
}
