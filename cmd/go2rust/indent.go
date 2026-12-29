package main

import "strings"

const indentStep = "    "

// indented is Rust text with each line indented by the brackets around it.
// rustfmt leaves a statement as it was written when a string in it is too
// long for a line. A line that starts inside a string or a comment stays
// as it is.
func indented(text string) string {
	inside := map[int]bool{}
	brackets := map[int]bool{}
	literal := func(start, end int) {
		for i := start; i < end; i++ {
			if text[i] == '\n' {
				inside[i+1] = true
			}
		}
	}
	lexRust(text, literal, literal, func(at int) {
		if strings.IndexByte("()[]{}", text[at]) >= 0 {
			brackets[at] = true
		}
	})
	var b strings.Builder
	var around []string
	for start := 0; start < len(text); {
		end := start + indexOr(text[start:], "\n")
		code := start
		for code < end && (text[code] == ' ' || text[code] == '\t') {
			code++
		}
		indent := ""
		if len(around) > 0 {
			indent = around[len(around)-1] + indentStep
		}
		leading := true
		for i := code; i < end; i++ {
			switch {
			case !brackets[i]:
				leading = false
			case strings.IndexByte("([{", text[i]) >= 0:
				leading = false
				around = append(around, indent)
			case len(around) > 0:
				if leading {
					indent = around[len(around)-1]
				}
				around = around[:len(around)-1]
			}
		}
		if inside[start] {
			b.WriteString(text[start:end])
		} else if code < end {
			b.WriteString(indent)
			b.WriteString(text[code:end])
		}
		if end < len(text) {
			b.WriteByte('\n')
		}
		start = end + 1
	}
	return b.String()
}
