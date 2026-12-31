package plain

import (
	"strings"
	"unicode"
)

func words(name string) []string {
	var list []string
	for _, part := range strings.Split(name, "_") {
		letters := []rune(part)
		start := 0
		for i := 1; i < len(letters); i++ {
			if startsWord(letters, i) {
				list = append(list, string(letters[start:i]))
				start = i
			}
		}
		if start < len(letters) {
			list = append(list, string(letters[start:]))
		}
	}
	return list
}

func startsWord(letters []rune, i int) bool {
	if !unicode.IsUpper(letters[i]) {
		return false
	}
	if !unicode.IsUpper(letters[i-1]) {
		return true
	}
	return i+1 < len(letters) && unicode.IsLower(letters[i+1]) && !isPlural(letters, i+1)
}

func isPlural(letters []rune, i int) bool {
	return letters[i] == 's' && (i+1 == len(letters) || unicode.IsUpper(letters[i+1]))
}

func snakeCase(name string) string {
	return strings.ToLower(strings.Join(words(name), "_"))
}

func upperCase(name string) string {
	return strings.ToUpper(strings.Join(words(name), "_"))
}

func camelCase(name string) string {
	var out strings.Builder
	last := rune(0)
	for _, word := range words(name) {
		letters := []rune(strings.ToLower(word))
		if unicode.IsDigit(last) && unicode.IsDigit(letters[0]) {
			out.WriteByte('_')
		}
		letters[0] = unicode.ToUpper(letters[0])
		out.WriteString(string(letters))
		last = letters[len(letters)-1]
	}
	return out.String()
}
