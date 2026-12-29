package main

import (
	"fmt"
)

const brace = "{x}"

func main() {
	s := "{}"
	fmt.Println("{", "}", "{{0}}", "\x00\u200b\\{n}", s, brace, "%d %", "tab\t")
	fmt.Println(fmt.Sprintf("{%s}%%{}", s), 'x', "a"+brace)
}
