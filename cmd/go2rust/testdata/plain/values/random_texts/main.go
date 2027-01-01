package main

import (
	"fmt"
	"strings"
)

func next(seed int) int {
	return (seed*1103515245 + 12345) % 2147483648
}

func made(seed int, most int) string {
	pieces := []string{"a", "b", "ab", "aa", "/", ".gz", "é", "e\u0301", "ß", "\u0130", "Σ", "ς", "世", "😀", "\x00", "\n", " ", "\u00a0", "K", "\u212a"}
	text := ""
	for range seed / 65536 % (most + 1) {
		seed = next(seed)
		text += pieces[seed/65536%len(pieces)]
	}
	return text
}

func show(text string, part string, other string, count int) {
	fmt.Printf("[%s] [%s] [%s] %d\n", text, part, other, count)
	fmt.Printf("[%s]\n", strings.Repeat(part, count))
	fmt.Printf("[%s]\n", strings.ReplaceAll(text, part, other))
	fmt.Printf("[%s]\n", strings.Replace(text, part, other, -1))
	fmt.Printf("[%s]\n", strings.Replace(text, part, other, 0))
	fmt.Printf("[%s]\n", strings.Replace(text, part, other, 1))
	fmt.Printf("[%s]\n", strings.Replace(text, part, other, 3))
	fmt.Printf("[%s]\n", strings.TrimPrefix(text, part))
	fmt.Printf("[%s]\n", strings.TrimSuffix(text, part))
	text = strings.TrimPrefix(text, part)
	text = strings.TrimSuffix(text, part)
	fmt.Printf("[%s]\n", text)
}

func main() {
	seed := 1
	for range 4000 {
		seed = next(seed)
		text := made(seed, 9)
		seed = next(seed)
		part := made(seed, 2)
		seed = next(seed)
		show(text, part, made(seed, 2), seed/65536%4)
	}
	for _, text := range []string{"", "Ab", "aZ09@[`{", "HELLO, World"} {
		fmt.Println(strings.ToLower(text))
	}
	times := 3
	fmt.Println(strings.Repeat("-", times), strings.Repeat("", 5), strings.Repeat("=", 0))
}
