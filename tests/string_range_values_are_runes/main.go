// The value of a range over a string is a rune, an int32: it adds to a
// rune, formats with %d and %x as a number, fills a rune field of a
// struct literal and goes to func(rune) parameters as Go's does.
package main

import (
	"fmt"
	"sort"
	"strconv"
	"strings"
	"unicode"
	"unicode/utf8"
)

func classify(r rune) string {
	switch {
	case unicode.IsUpper(r):
		return "U"
	case unicode.IsDigit(r):
		return "D"
	case unicode.IsSpace(r):
		return "S"
	}
	return "o"
}

func shift(c rune, k int) rune {
	if c >= 'a' && c <= 'z' {
		return 'a' + (c-'a'+rune(k))%26
	}
	return c
}

func main() {
	text := "Héllo, World 42 ünïcode!"
	counts := map[rune]int{}
	var sb strings.Builder
	var kinds []string
	var runes []rune
	for i, c := range text {
		counts[unicode.ToLower(c)]++
		sb.WriteRune(shift(c, 3))
		kinds = append(kinds, classify(c))
		runes = append(runes, c)
		switch c {
		case 'é', 'ü':
			fmt.Printf("%d:%c:%U:%q:%d:%v ", i, c, c, c, utf8.RuneLen(c), c)
		case ',':
			fmt.Print("comma ", string(c), " ", strconv.QuoteRune(c), " ")
		}
		if c > 127 {
			fmt.Print(byte(c), int(c), " ")
		}
	}
	fmt.Println()
	fmt.Println(sb.String())
	fmt.Println(strings.Join(kinds, ""))
	fmt.Println(len(runes), string(runes[:5]))
	keys := make([]rune, 0, len(counts))
	for k := range counts {
		keys = append(keys, k)
	}
	sort.Slice(keys, func(i, j int) bool { return keys[i] < keys[j] })
	for _, k := range keys {
		if counts[k] > 1 {
			fmt.Printf("%c=%d ", k, counts[k])
		}
	}
	fmt.Println()
	digits := 0
	for _, c := range text {
		if '0' <= c && c <= '9' {
			digits = digits*10 + int(c-'0')
		}
	}
	fmt.Println(digits)
	upper := strings.Map(func(r rune) rune {
		if strings.ContainsRune("lo", r) {
			return unicode.ToUpper(r)
		}
		return r
	}, text)
	fmt.Println(upper)
	vowels := 0
	isVowel := func(r rune) bool { return strings.IndexRune("aeiouéüï", r) >= 0 }
	for _, c := range strings.ToLower(text) {
		if isVowel(c) {
			vowels++
		}
	}
	fmt.Println("vowels", vowels)
	done := make(chan rune)
	for _, c := range "abc" {
		go func() { done <- c + 1 }()
	}
	got := []rune{<-done, <-done, <-done}
	sort.Slice(got, func(i, j int) bool { return got[i] < got[j] })
	fmt.Println(string(got), got)
	var last rune
	for _, last = range "xyz" {
	}
	fmt.Println(last, string(last))
	type tok struct {
		r    rune
		kind string
	}
	var toks []tok
	for _, c := range "a1 " {
		toks = append(toks, tok{c, classify(c)})
	}
	fmt.Println(toks)
	fmt.Println(fmt.Sprint('x'), fmt.Sprintf("%x", 'é'))
}
