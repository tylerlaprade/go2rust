package plain

import (
	"strings"
	"unicode"
)

func calculates(list []*node) bool {
	for i, n := range list {
		if canOverflow(list, i) || calculates(n.kids) {
			return true
		}
	}
	return false
}

func canOverflow(list []*node, i int) bool {
	switch text := list[i].text; text {
	case "+", "+=":
		return !matches(list[i+1:], "&") && !strings.HasPrefix(list[i+1].text, `"`)
	case "-=", "*=":
		return true
	case "*":
		return joinsTwo(list, i)
	case "-":
		return joinsTwo(list, i) || !unicode.IsDigit(firstLetter(list[i+1].text))
	}
	return false
}

func joinsTwo(list []*node, i int) bool {
	return i > 0 && i+1 < len(list) && (isOperand(list[i-1]) || isGroup(list[i-1]))
}

func firstLetter(name string) rune {
	for _, r := range strings.TrimLeft(strings.TrimPrefix(name, "r#"), "_") {
		return r
	}
	return 0
}
