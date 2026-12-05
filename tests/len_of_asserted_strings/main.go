package main

import "fmt"

// len of a type assertion to string is the length of the String the
// interface holds, which the assertion gives itself, not in a cell: it was
// read as a cell and did not build.

type job struct {
	args []any
}

func main() {
	var v any = "hello"
	n := len(v.(string))
	vals := []any{"ab", []int{1, 2, 3}, map[string]int{"a": 1}}
	fmt.Println(n, len(vals[0].(string)), len(vals[1].([]int)), len(vals[2].(map[string]int)))
	j := job{args: []any{"xyz"}}
	fmt.Println(len(j.args[0].(string)))
	for _, s := range []any{"four", "fives"} {
		fmt.Println(len(s.(string)))
	}
	if s, ok := v.(string); ok {
		fmt.Println(len(s))
	}
}
