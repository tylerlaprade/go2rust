package main

import (
	"fmt"
)

type Copied struct{ Copy int }
type Option struct{ Some string }

func format(println int) int  { return println * 2 }
func vec() string             { return "v" }
func drop(iter string) string { return iter + "!" }
func main() {
	print := Copied{4}
	to_string := Option{"s"}
	clone := to_string
	fmt.Println(format(print.Copy), vec(), drop(clone.Some), to_string == clone)
}
