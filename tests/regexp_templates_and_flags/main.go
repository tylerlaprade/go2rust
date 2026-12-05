package main

// Named groups expanded in a replacement template, ReplaceAllStringFunc,
// Split, (?i), (?m), lazy repetition and QuoteMeta.

import (
	"fmt"
	"regexp"
	"strings"
)

func main() {
	email := regexp.MustCompile(`^[a-z0-9._%+-]+@[a-z0-9.-]+\.[a-z]{2,}$`)
	for _, s := range []string{"ada@example.com", "bad@", "x.y+z@sub.domain.org"} {
		fmt.Println(s, email.MatchString(s))
	}
	date := regexp.MustCompile(`(?P<year>\d{4})-(?P<month>\d{2})-(?P<day>\d{2})`)
	m := date.FindStringSubmatch("released on 2024-03-15, patched 2024-04-01")
	for i, name := range date.SubexpNames() {
		if name != "" {
			fmt.Printf("%s=%s ", name, m[i])
		}
	}
	fmt.Println()
	fmt.Println(date.ReplaceAllString("2024-03-15 and 2025-12-31", "${day}/${month}/${year}"))
	words := regexp.MustCompile(`\b(\w)(\w*)\b`)
	fmt.Println(words.ReplaceAllStringFunc("hello big world", func(w string) string { return strings.ToUpper(w[:1]) + w[1:] }))
	split := regexp.MustCompile(`\s*[,;]\s*`)
	fmt.Printf("%q\n", split.Split("a , b;c ;  d", -1))
	ci := regexp.MustCompile(`(?i)go(lang)?`)
	fmt.Println(ci.FindAllStringIndex("Go golang GOLANG gopher", -1))
	fmt.Println(regexp.QuoteMeta("1+1=2? [yes]"))
	multi := regexp.MustCompile(`(?m)^\s*#\s*(.+)$`)
	for _, sm := range multi.FindAllStringSubmatch("# Title\ntext\n  #  Section 2\n", -1) {
		fmt.Printf("[%s] ", sm[1])
	}
	fmt.Println()
	lazy := regexp.MustCompile(`<.+?>`)
	fmt.Println(lazy.FindAllString("<a><b></b></a>", -1))
	fmt.Println(regexp.MustCompile(`a{2,3}|b+|c*d`).FindAllString("aaaa bbb ccd d aa", -1))
}
