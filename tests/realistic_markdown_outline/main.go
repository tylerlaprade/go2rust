package main

import (
	"bufio"
	"fmt"
	"os"
	"regexp"
	"strings"
	"unicode"
)

// Reads a markdown document on stdin and prints its outline, a table of
// contents with anchors, the links it has, and the words it uses most.

type Heading struct {
	Level  int
	Text   string
	Anchor string
	Line   int
}

type Doc struct {
	Headings []Heading
	Links    map[string][]int
	Words    map[string]int
	Code     int
	lines    int
}

var linkRE = regexp.MustCompile(`\[([^\]]+)\]\(([^)]+)\)`)

func slug(s string) string {
	var b strings.Builder
	dash := false
	for _, r := range strings.ToLower(s) {
		switch {
		case unicode.IsLetter(r) || unicode.IsDigit(r):
			b.WriteRune(r)
			dash = false
		case !dash && b.Len() > 0:
			b.WriteByte('-')
			dash = true
		}
	}
	return strings.TrimSuffix(b.String(), "-")
}

func parse(sc *bufio.Scanner) *Doc {
	d := &Doc{Links: map[string][]int{}, Words: map[string]int{}}
	seen := map[string]int{}
	inCode := false
	for sc.Scan() {
		d.lines++
		line := sc.Text()
		if strings.HasPrefix(line, "```") {
			inCode = !inCode
			if inCode {
				d.Code++
			}
			continue
		}
		if inCode {
			continue
		}
		if level := len(line) - len(strings.TrimLeft(line, "#")); level > 0 && level <= 6 && strings.HasPrefix(line[level:], " ") {
			text := strings.TrimSpace(line[level:])
			anchor := slug(text)
			if n := seen[anchor]; n > 0 {
				seen[anchor]++
				anchor = fmt.Sprintf("%s-%d", anchor, n)
			} else {
				seen[anchor] = 1
			}
			d.Headings = append(d.Headings, Heading{level, text, anchor, d.lines})
		}
		for _, m := range linkRE.FindAllStringSubmatch(line, -1) {
			d.Links[m[2]] = append(d.Links[m[2]], d.lines)
		}
		words := strings.FieldsFunc(linkRE.ReplaceAllString(line, "$1"), func(r rune) bool {
			return !unicode.IsLetter(r) && r != '\''
		})
		for _, w := range words {
			w = strings.ToLower(strings.Trim(w, "'"))
			if len(w) > 3 {
				d.Words[w]++
			}
		}
	}
	return d
}

func main() {
	sc := bufio.NewScanner(os.Stdin)
	d := parse(sc)
	fmt.Printf("%d lines, %d headings, %d code blocks\n", d.lines, len(d.Headings), d.Code)
	min := 7
	for _, h := range d.Headings {
		if h.Level < min {
			min = h.Level
		}
	}
	for _, h := range d.Headings {
		fmt.Printf("%s- [%s](#%s) (line %d)\n", strings.Repeat("  ", h.Level-min), h.Text, h.Anchor, h.Line)
	}
	type kv struct {
		k string
		v []int
	}
	var links []kv
	for k, v := range d.Links {
		links = append(links, kv{k, v})
	}
	for i := 1; i < len(links); i++ {
		for j := i; j > 0 && links[j].k < links[j-1].k; j-- {
			links[j], links[j-1] = links[j-1], links[j]
		}
	}
	for _, l := range links {
		fmt.Printf("link %-28s lines %v\n", l.k, l.v)
	}
	type wc struct {
		w string
		n int
	}
	var top []wc
	for w, n := range d.Words {
		top = append(top, wc{w, n})
	}
	less := func(a, b wc) bool {
		if a.n != b.n {
			return a.n > b.n
		}
		return a.w < b.w
	}
	for i := range top {
		for j := i + 1; j < len(top); j++ {
			if less(top[j], top[i]) {
				top[i], top[j] = top[j], top[i]
			}
		}
	}
	if len(top) > 5 {
		top = top[:5]
	}
	for i, t := range top {
		fmt.Printf("%d. %s x%d\n", i+1, t.w, t.n)
	}
}
