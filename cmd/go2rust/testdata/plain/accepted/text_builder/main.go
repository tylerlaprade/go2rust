package main

import (
	"fmt"
	"strings"
)

func row(width int, mark string) string {
	var line strings.Builder
	line.WriteByte('|')
	for i := 0; i < width; i++ {
		if i > 0 {
			line.WriteRune('λ')
		}
		line.WriteString(mark)
	}
	line.WriteString("|")
	return line.String()
}

func main() {
	var page strings.Builder
	fmt.Printf("[%s]\n", page.String())
	for i := 1; i < 4; i++ {
		page.WriteString(row(i, "ab") + "\n")
		fmt.Fprintf(&page, "%d: %s %5d\n", i, row(i, "-"), i*7)
	}
	first := page.String()
	page.WriteString(page.String())
	fmt.Print(first, page.String())
	page.Reset()
	fmt.Println(page.String() == "", len(first))
	page.WriteString("again " + page.String() + strings.TrimSpace("  trimmed "))
	fmt.Println(page.String(), strings.HasPrefix(page.String(), "again"))

	words := strings.Builder{}
	for _, word := range []string{"one", "two", "three"} {
		var inner strings.Builder
		inner.WriteString(word)
		inner.WriteString("!")
		words.WriteString(inner.String())
	}
	fmt.Println(words.String(), first)
}
