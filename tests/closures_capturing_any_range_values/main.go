package main

import (
	"fmt"
	"strings"
)

func run(f func()) { f() }

func main() {
	var out []string
	var later []func() string
	for i, v := range []any{1, "a", 2.5, nil, []int{7}} {
		run(func() { out = append(out, fmt.Sprintf("%d=%v", i, v)) })
		later = append(later, func() string { return fmt.Sprintf("%T", v) })
		fmt.Println(func() any { return v }())
	}
	for _, f := range later {
		out = append(out, f())
	}
	fmt.Println(strings.Join(out, " "))
}
