package main

import (
	"cmp"
	"fmt"
	"regexp"
	"slices"
	"strconv"
	"strings"
)

const (
	statementsAtOnce = 500
	pieceEdge        = "go2rust_piece_edge;"
)

var (
	pieceEdgeLine    = regexp.MustCompile(`(?m)^ *` + pieceEdge + `\n`)
	pieceName        = regexp.MustCompile(`(?m)^( *)go2rust_piece_(\d+);\n`)
	blockExpressions = []string{"if", "for", "while", "loop", "match", "unsafe", "{"}
)

type textRange struct {
	start, end int
}

type rustBlock struct {
	braces, inFunction, function, macro bool
	first                               string
	statements                          int
	cuts                                []int
}

func longStatementRuns(text string, limit int) []textRange {
	var runs []textRange
	blocks := []*rustBlock{{}}
	endStatement := func(end int) {
		b := blocks[len(blocks)-1]
		b.first, b.function = "", false
		if !b.braces || !b.inFunction || b.macro {
			return
		}
		b.statements++
		if line, ok := statementBelow(text, end); ok && b.statements >= limit {
			b.cuts = append(b.cuts, line)
			b.statements = 0
		}
	}
	lexRust(text, func(start, end int) {
		b, word := blocks[len(blocks)-1], text[start:end]
		b.first = cmp.Or(b.first, word)
		b.function = b.function || word == "fn"
	}, func(int, int) {}, func(at int) {
		b := blocks[len(blocks)-1]
		switch c := text[at]; c {
		case '{', '(', '[':
			b.first = cmp.Or(b.first, string(c))
			blocks = append(blocks, &rustBlock{
				braces:     c == '{',
				inFunction: b.inFunction || b.function && c == '{',
				macro:      b.macro || c == '{' && strings.HasSuffix(strings.TrimRight(text[:at], " "), "!"),
			})
		case '}', ')', ']':
			if len(blocks) == 1 {
				return
			}
			for i := 1; i < len(b.cuts); i++ {
				runs = append(runs, textRange{b.cuts[i-1], b.cuts[i]})
			}
			blocks = blocks[:len(blocks)-1]
			outer := blocks[len(blocks)-1]
			first := outer.first
			if c == '}' && outer.function {
				outer.first, outer.function = "", false
			} else if c == '}' && (slices.Contains(blockExpressions, first) || strings.HasPrefix(first, "'")) && wordStartsStatement(text, at+1) {
				endStatement(at + 1)
			}
		case ';':
			endStatement(at + 1)
		}
	})
	slices.SortFunc(runs, func(a, b textRange) int {
		return cmp.Or(cmp.Compare(a.start, b.start), cmp.Compare(b.end, a.end))
	})
	return runs
}

func statementBelow(text string, end int) (int, bool) {
	rest := strings.TrimLeft(text[end:], " \t")
	if !strings.HasPrefix(rest, "\n") {
		return 0, false
	}
	below := strings.TrimLeft(rest[1:], " \t")
	return len(text) - len(rest) + 1, below != "" && below[0] != '\n' && below[0] != '}'
}

func wordStartsStatement(text string, at int) bool {
	for at < len(text) {
		switch {
		case strings.IndexByte(" \t\n", text[at]) >= 0:
			at++
		case strings.HasPrefix(text[at:], "//"):
			at += indexOr(text[at:], "\n")
		case strings.HasPrefix(text[at:], "/*"):
			at = blockCommentEnd(text, at)
		default:
			end := at
			for end < len(text) && isWordByte(text[end]) {
				end++
			}
			return end > at && text[at:end] != "else" && text[at:end] != "as"
		}
	}
	return false
}

func takeLongRuns(text string, limit int) (string, []string) {
	runs := longStatementRuns(text, limit)
	pieces := make([]string, len(runs))
	next := 0
	var without func(start, end int) string
	without = func(start, end int) string {
		var b strings.Builder
		for next < len(runs) && runs[next].start < end {
			i, run := next, runs[next]
			next++
			fmt.Fprintf(&b, "%sgo2rust_piece_%d;\n", text[start:run.start], i)
			pieces[i] = without(run.start, run.end)
			start = run.end
		}
		b.WriteString(text[start:end])
		return b.String()
	}
	return without(0, len(text)), pieces
}

func putLongRunsBack(formatted string, pieces []string, format func(string) (string, error)) (string, error) {
	placed := 0
	for {
		names := pieceName.FindAllStringSubmatch(formatted, -1)
		if len(names) == 0 {
			break
		}
		var functions strings.Builder
		for _, name := range names {
			i, err := strconv.Atoi(name[2])
			if err != nil || i >= len(pieces) {
				return "", fmt.Errorf("rustfmt wrote %q, which names no statements", name[0])
			}
			depth := max(len(name[1])/4, 1)
			fmt.Fprintf(&functions, "fn piece() %s\n%s\n%s%s\n%s\n", strings.Repeat("{\n", depth), pieceEdge, pieces[i], pieceEdge, strings.Repeat("}", depth))
		}
		text, err := format(functions.String())
		if err != nil {
			return "", err
		}
		parts := pieceEdgeLine.Split(text, -1)
		if len(parts) != 2*len(names)+1 {
			return "", fmt.Errorf("rustfmt wrote %d parts for %d pieces", len(parts), len(names))
		}
		next := 0
		formatted = pieceName.ReplaceAllStringFunc(formatted, func(string) string {
			next++
			return parts[2*next-1]
		})
		placed += len(names)
	}
	if placed != len(pieces) {
		return "", fmt.Errorf("rustfmt kept %d of %d pieces", placed, len(pieces))
	}
	return formatted, nil
}
