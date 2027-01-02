package plain

import (
	"slices"
	"strings"
)

func isComparison(text string) bool {
	return slices.Contains([]string{"==", "!=", "<", "<=", ">", ">="}, text)
}

func firstLetter(name string) rune {
	for _, r := range strings.TrimLeft(strings.TrimPrefix(name, "r#"), "_") {
		return r
	}
	return 0
}
