package main

import (
	"encoding/json"
	"fmt"
	"os"
	"strconv"
)

type user struct {
	Name string   `json:"name"`
	Tags []string `json:"tags"`
}

func once(i int) int {
	text, _ := json.Marshal(user{"gopher", []string{"a", "b"}})
	var back user
	json.Unmarshal(text, &back)
	return len(back.Tags)
}

func main() {
	n, _ := strconv.Atoi(os.Args[1])
	total := 0
	for i := range n {
		total += once(i)
	}
	fmt.Println(total)
}
