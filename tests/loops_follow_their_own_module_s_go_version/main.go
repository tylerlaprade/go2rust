package main

import (
	"fmt"

	"example.com/older"
	"example.com/unversioned"
)

func show(what string, read []func() int) {
	fmt.Print(what, ":")
	for _, f := range read {
		fmt.Print(" ", f())
	}
	fmt.Println()
}

func clauses() (read []func() int) {
	for i := 0; i < 3; i++ {
		read = append(read, func() int { return i })
	}
	return read
}

func main() {
	show("this module", clauses())
	show("go 1.21", older.Clauses())
	show("go 1.21, range", older.Range())
	show("go 1.21, a file for 1.22", older.Newer())
	show("no go line", unversioned.Clauses())
	show("no go line, range", unversioned.Range())
}
