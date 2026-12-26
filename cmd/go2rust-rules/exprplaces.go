package main

import (
	"fmt"
	"go/token"
	"regexp"
	"slices"
	"strconv"
	"strings"
)

type place struct {
	line     uint32
	fn, file uint16
}

const noFunction = 0xffff

var nowhere = place{fn: noFunction}

func (p place) in(kind string) string {
	return fmt.Sprintf("/*\x01%sL%dF%dG%d*/", kind, p.line, p.fn, p.file)
}

type placing struct {
	statement   place
	expressions []place
}

func (p *placing) now() place {
	if n := len(p.expressions); n > 0 {
		return p.expressions[n-1]
	}
	return p.statement
}

type placer struct {
	outer []placing
	placing
	kept []bool
}

func (p *placer) open(at place) {
	p.expressions = append(p.expressions, at)
}

func (p *placer) close() {
	p.expressions = p.expressions[:len(p.expressions)-1]
}

func (p *placer) enterLiteral() {
	p.outer = append(p.outer, p.placing)
	p.placing = placing{statement: p.statement}
}

func (p *placer) leaveLiteral() {
	last := len(p.outer) - 1
	p.placing, p.outer = p.outer[last], p.outer[:last]
}

func (p *placer) keep(kept bool) bool {
	p.kept = append(p.kept, kept)
	return kept
}

func (p *placer) wasKept() bool {
	last := len(p.kept) - 1
	kept := p.kept[last]
	p.kept = p.kept[:last]
	return kept
}

var placeMark = regexp.MustCompile("^/\\*\x01(?:(<?)L(\\d+)F(\\d+)G(\\d+)E?|([N>{}]))\\*/$")

type word struct {
	text  string
	start int
	at    place
}

func takeExpressionMarks(text string) (string, []word) {
	if !strings.Contains(text, "/*\x01<") && !strings.Contains(text, "/*\x01{") {
		return text, nil
	}
	var placed []word
	p := placer{placing: placing{statement: nowhere}}
	var b strings.Builder
	copied := 0
	drop := func(start, end int) {
		b.WriteString(text[copied:start])
		copied = end
	}
	lexRust(text, func(start, end int) {
		placed = append(placed, word{text: text[start:end], at: p.now()})
	}, func(start, end int) {
		m := placeMark.FindStringSubmatch(text[start:end])
		if m == nil {
			return
		}
		switch m[5] {
		case "N":
			p.statement = nowhere
			return
		case ">":
			p.close()
		case "{":
			p.enterLiteral()
		case "}":
			p.leaveLiteral()
		case "":
			at := place{line: uint32(atoi(m[2])), fn: uint16(atoi(m[3])), file: uint16(atoi(m[4]))}
			if m[1] == "" {
				p.statement = at
				return
			}
			p.open(at)
		}
		drop(start, end)
	})
	b.WriteString(text[copied:])
	return b.String(), placed
}

func atoi(s string) int {
	n, err := strconv.Atoi(s)
	if err != nil {
		panic(err)
	}
	return n
}

func (g *goFuncs) expressionPlace(fset *token.FileSet, pos token.Pos, around place, fl *fileLines) place {
	at := fset.Position(pos)
	if instead, moved := g.readAt[pos]; moved {
		at.Line = fset.Position(instead).Line
	}
	p := place{line: uint32(at.Line), fn: around.fn, file: fl.file(lineFile(at.Filename, fl.goFile))}
	if around == nowhere {
		p.fn = fl.function(g.initializer, "", false)
	}
	return p
}

func (fl *fileLines) function(name, rust string, takesArguments bool) uint16 {
	i := slices.Index(fl.funcs, name)
	if i < 0 {
		i = len(fl.funcs)
		fl.funcs = append(fl.funcs, name)
		fl.rust = append(fl.rust, rust)
		fl.takesArguments = append(fl.takesArguments, takesArguments)
	}
	return uint16(i)
}

func (fl *fileLines) file(name string) uint16 {
	k := slices.Index(fl.files, name)
	if k < 0 {
		k = len(fl.files)
		fl.files = append(fl.files, name)
	}
	return uint16(k)
}

const (
	wholeLine   = 0xffff
	opensAnExpr = " ([{*&-!|<"
)

func placeWords(text string, statements []goRun, placed []word) ([]goRun, error) {
	if placed == nil {
		return statements, nil
	}
	var words []word
	lexRust(text, func(start, end int) {
		words = append(words, word{text: text[start:end], start: start})
	}, func(int, int) {})
	if !slices.EqualFunc(words, placed, func(a, b word) bool { return a.text == b.text }) {
		for i := range statements {
			statements[i].line = 0
		}
		return statements, fmt.Errorf("rustfmt changed more than the layout, so the calls in this file report no Go line")
	}
	var runs []goRun
	now := nowhere
	next, offset := 0, 0
	for i, l := range strings.SplitAfter(text, "\n") {
		rust := uint32(i + 1)
		seen := map[place]bool{}
		for len(statements) > 0 && statements[0].rust <= rust {
			now = statements[0].place
			runs = append(runs, statements[0])
			statements = statements[1:]
		}
		for ; next < len(words) && words[next].start < offset+len(l); next++ {
			at := placed[next].at
			seen[at] = true
			if at == now {
				continue
			}
			start := words[next].start
			for start > offset && strings.IndexByte(opensAnExpr, text[start-1]) >= 0 {
				start--
			}
			now = at
			runs = append(runs, goRun{rust: rust, column: uint16(min(start-offset+1, wholeLine-1)), place: at})
		}
		if len(seen) > 1 {
			runs = append(runs, goRun{rust: rust, column: wholeLine, place: place{fn: now.fn, file: now.file}}, goRun{rust: rust + 1, place: now})
		}
		offset += len(l)
	}
	return runs, nil
}

func lexRust(text string, onWord, onComment func(start, end int)) {
	for i := 0; i < len(text); {
		end := i + 1
		switch c := text[i]; {
		case strings.HasPrefix(text[i:], "//"):
			end = i + indexOr(text[i:], "\n")
			onComment(i, end)
		case strings.HasPrefix(text[i:], "/*"):
			end = blockCommentEnd(text, i)
			onComment(i, end)
		case c == '"':
			end = quotedEnd(text, i)
			onWord(i, end)
		case c == '\'':
			end = charEnd(text, i)
			onWord(i, end)
		case isWordByte(c):
			for end < len(text) && isWordByte(text[end]) {
				end++
			}
			switch w := text[i:end]; {
			case (w == "use" || w == "mod") && !strings.HasSuffix(text[:i], "r#"):
				end = i + min(indexOr(text[i:], ";"), indexOr(text[i:], " {\n"))
			case (w == "r" || w == "br" || w == "cr") && end < len(text) && (text[end] == '"' || text[end] == '#' && strings.TrimLeft(text[end:], "#")[:1] == "\""):
				hashes := text[end : end+strings.IndexByte(text[end:], '"')]
				body := end + len(hashes) + 1
				end = body + indexOr(text[body:], "\""+hashes) + 1 + len(hashes)
				onWord(i, end)
			default:
				onWord(i, end)
			}
		}
		i = end
	}
}

func isWordByte(c byte) bool {
	return c == '_' || c >= '0' && c <= '9' || c >= 'a' && c <= 'z' || c >= 'A' && c <= 'Z' || c >= 0x80
}

func indexOr(s, sep string) int {
	if i := strings.Index(s, sep); i >= 0 {
		return i
	}
	return len(s)
}

func blockCommentEnd(text string, i int) int {
	depth := 0
	for i < len(text) {
		switch {
		case strings.HasPrefix(text[i:], "/*"):
			depth++
			i += 2
		case strings.HasPrefix(text[i:], "*/"):
			depth--
			i += 2
			if depth == 0 {
				return i
			}
		default:
			i++
		}
	}
	return i
}

func quotedEnd(text string, i int) int {
	quote := text[i]
	for i++; i < len(text) && text[i] != quote; i++ {
		if text[i] == '\\' {
			i++
		}
	}
	return min(i+1, len(text))
}

func charEnd(text string, i int) int {
	if strings.HasPrefix(text[i+1:], "\\") {
		return quotedEnd(text, i)
	}
	end := i + 1
	for end < len(text) && isWordByte(text[end]) {
		end++
	}
	if end == i+1 {
		return min(i+3, len(text))
	}
	if end < len(text) && text[end] == '\'' {
		end++
	}
	return end
}
