package main

import (
	"fmt"
	"regexp"
	"strings"
)

// Alternations whose branches are literals: regexp/syntax's parser takes
// each branch's literal from the result of a function that returns the
// Regexp's own Rune field among two results.

var kv = regexp.MustCompile(`(\w+)=("[^"]*"|\S+)`)

func main() {
	for _, pat := range []string{`ab|cd`, `x|y+`, `a+|b`, `cat|dog|bird`, `(GET|POST) (/\S*)`} {
		re := regexp.MustCompile(pat)
		fmt.Printf("%-18s %v\n", re.String(), re.FindAllString("ab cd xyy aab cat dog bird GET /users POST /orders", -1))
	}
	line := `level=warn msg="disk almost full" free=3%`
	for _, m := range kv.FindAllStringSubmatch(line, -1) {
		fmt.Printf("%s => %s\n", m[1], strings.Trim(m[2], `"`))
	}
	fmt.Println(regexp.MustCompile(`^(yes|no|maybe)$`).MatchString("maybe"))
}
