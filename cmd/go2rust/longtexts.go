package main

import (
	"regexp"
	"slices"
	"strings"
)

var textOrNot = regexp.MustCompile(`//[^\n]*|/\*(?s:.*?)\*/|'(?:[^'\\]|\\.[^']*)'|r"[^"]*"|r#+"|"(?:[^"\\]|\\(?s:.))*"`)

const widestKept = 61

var standIn = `"` + strings.Repeat("x", widestKept-2) + `"`

func eachText(rust string, replace func(string) string) string {
	var out strings.Builder
	for {
		at := textOrNot.FindStringIndex(rust)
		if at == nil {
			out.WriteString(rust)
			return out.String()
		}
		found := rust[at[0]:at[1]]
		if hashes, raw := strings.CutPrefix(found, "r#"); raw {
			closing := `"#` + strings.TrimSuffix(hashes, `"`)
			at[1] += strings.Index(rust[at[1]:], closing) + len(closing)
			found = rust[at[0]:at[1]]
		}
		out.WriteString(rust[:at[0]])
		if strings.HasSuffix(strings.TrimRight(found, "#"), `"`) && !strings.HasPrefix(found, "/") {
			found = replace(found)
		}
		out.WriteString(found)
		rust = rust[at[1]:]
	}
}

func tooWide(text string) bool {
	return slices.ContainsFunc(strings.Split(text, "\n"), func(line string) bool { return len([]rune(line)) > widestKept })
}

func formatAroundLongTexts(rust string, format func(string) (string, error)) (string, error) {
	var texts []string
	short := eachText(rust, func(text string) string {
		texts = append(texts, text)
		if tooWide(text) {
			return standIn
		}
		return text
	})
	formatted, err := format(short)
	if err != nil || short == rust {
		return formatted, err
	}
	whole := eachText(formatted, func(string) string {
		text := texts[0]
		texts = texts[1:]
		return text
	})
	return format(whole)
}
