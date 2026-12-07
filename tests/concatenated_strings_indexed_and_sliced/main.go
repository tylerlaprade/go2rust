// A concatenation in parentheses indexed or sliced, (a + b)[i] and
// (a + b)[1:3]: the bytes and substrings of the joined string.
package main

import (
	"fmt"
	"strings"
)

type Path struct {
	Dir, File string
}

func (p Path) Ext() string {
	full := p.Dir + "/" + p.File
	if i := strings.LastIndexByte(full, '.'); i >= 0 {
		return (p.Dir + "/" + p.File)[i:]
	}
	return ""
}

func checksum(parts ...string) int {
	sum := 0
	for i := 0; i < len(strings.Join(parts, "")); i++ {
		sum += int((parts[0] + strings.Join(parts[1:], ""))[i])
	}
	return sum
}

func main() {
	a, b := "ab", "cd"
	for i := 0; i < len(a+b); i++ {
		fmt.Print((a + b)[i], " ")
	}
	fmt.Println()
	fmt.Println(len(a+b), (a + b)[1:3], (a + "!")[2], (b + a)[:1], (a + b + a)[3:])
	s := (a + b)[:2] + (b + a)[2:]
	fmt.Println(s, string((a + b)[3]), (a + b)[0] == 'a')
	p := Path{"src", "main.go"}
	fmt.Println(p.Ext(), Path{"x", "README"}.Ext() == "")
	fmt.Println(checksum("go", "to", "rust"))
	words := []string{"alpha", "beta"}
	initials := ""
	for _, w := range words {
		initials += string((w + "?")[0])
	}
	fmt.Println(initials, (words[0] + words[1])[4:6])
}
