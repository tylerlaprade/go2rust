package main

import (
	"bytes"
	"fmt"
	"go/ast"
	"go/token"
	"regexp"
	"sort"
	"strconv"
	"strings"

	"go2rust/rules"
)

var (
	commentMark   = regexp.MustCompile("/\\*\x01([CDHTUABZ])(\\d+)(?::(\\d+))?\\*/\n?")
	anyMark       = regexp.MustCompile("/\\*\x01[^*]*\\*/")
	goDirective   = regexp.MustCompile(`^(?:[a-z0-9]+:[a-z0-9]|line |extern |export )`)
	rustDocMarker = regexp.MustCompile(`^[/!]`)
	listItem      = regexp.MustCompile(`^( *)((?:(?:[-*+]|[0-9]{1,9}[.)]) {1,4})+)( *)[^ ]`)
	docRule       = regexp.MustCompile(`^ *(?:-(?: *-){2,}|\*(?: *\*){2,}) *$`)
)

type commentPlace struct {
	kind       byte
	from, to   token.Pos
	start, end int
	above      []*goComment
	beside     []*goComment
	below      []*goComment
}

func (p *commentPlace) startsSomething() bool {
	return p.kind == 'C' || p.kind == 'D' || p.kind == 'H' || p.kind == 'A' || p.kind == 'Z'
}

const ownLineMark = "//\x01"

var lineStart = regexp.MustCompile("(?m)^//")

var besideCode = regexp.MustCompile("(?m)^([ \\t]*[^ \\t\\n].*?)[ \\t]*(" + ownLineMark + ")")

func ownLines(comment string) string {
	return lineStart.ReplaceAllString(comment, ownLineMark)
}

// onOwnLines puts each comment that had a line to itself in Go on a line
// of its own, indented as the code below it: rustfmt writes one that
// follows a short item beside it, or lines it up with a comment there.
func onOwnLines(rust string) string {
	if !strings.Contains(rust, ownLineMark) {
		return rust
	}
	lines := strings.SplitAfter(besideCode.ReplaceAllString(rust, "${1}\n${2}"), "\n")
	indent := ""
	for i := len(lines) - 1; i >= 0; i-- {
		code := strings.TrimLeft(lines[i], " \t")
		if comment, own := strings.CutPrefix(code, ownLineMark); own {
			lines[i] = indent + "//" + comment
			continue
		}
		if strings.TrimSpace(anyMark.ReplaceAllString(code, "")) == "" {
			continue
		}
		indent = lines[i][:len(lines[i])-len(code)]
		if strings.ContainsRune(")]}", rune(code[0])) {
			indent += "    "
		}
	}
	return strings.Join(lines, "")
}

type goComment struct {
	lines    []*ast.Comment
	from, to token.Pos
	doc      token.Pos
}

type goSource struct {
	file *token.File
	text []byte
}

func (s goSource) line(p token.Pos) int {
	return s.file.PositionFor(p, false).Line
}

func (s goSource) holds(p token.Pos) bool {
	return int(p) >= s.file.Base() && int(p) <= s.file.Base()+s.file.Size()
}

func (s goSource) between(from, to token.Pos) string {
	return string(s.text[s.file.Offset(from):s.file.Offset(to)])
}

func (s goSource) blankAbove(p token.Pos) bool {
	line := s.line(p)
	if line < 2 {
		return false
	}
	above := s.text[s.file.Offset(s.file.LineStart(line-1)):s.file.Offset(s.file.LineStart(line))]
	return len(bytes.TrimSpace(above)) == 0
}

func (s goSource) blankBetween(from, to token.Pos) bool {
	for line := s.line(from) + 1; line < s.line(to); line++ {
		if s.blankAbove(s.file.LineStart(line + 1)) {
			return true
		}
	}
	return false
}

type rustText struct {
	bytes.Buffer
}

func (t *rustText) startLine() {
	if t.Len() > 0 && !bytes.HasSuffix(t.Bytes(), []byte("\n")) {
		t.WriteString("\n")
	}
}

func (t *rustText) blankLine() {
	if t.Len() > 0 && !bytes.HasSuffix(t.Bytes(), []byte("\n\n")) {
		t.WriteString("\n")
	}
}

func withComments(rust string, fset *token.FileSet, file *ast.File, parsed sourceReader) (string, error) {
	marks := commentMark.FindAllStringSubmatchIndex(rust, -1)
	if len(marks) == 0 {
		return rust, nil
	}
	source := goSource{file: fset.File(file.Package)}
	comments := goComments(file)
	if len(comments) > 0 {
		text, read := parsed(source.file.Name())
		if !read {
			return "", fmt.Errorf("%s was not parsed by this translation", source.file.Name())
		}
		source.text = text
	}
	places := make([]*commentPlace, 0, len(marks))
	for _, m := range marks {
		from, _ := strconv.Atoi(rust[m[4]:m[5]])
		place := &commentPlace{kind: rust[m[2]], from: token.Pos(from), to: token.Pos(from), start: m[0], end: m[1]}
		if m[6] >= 0 {
			to, _ := strconv.Atoi(rust[m[6]:m[7]])
			place.to = token.Pos(to)
		}
		places = append(places, place)
	}
	var atEnd []*goComment
	if len(comments) > 0 {
		atEnd = placeComments(comments, places, source)
	}
	out := &rustText{}
	last := 0
	for i, place := range places {
		out.WriteString(rust[last:place.start])
		last = place.end
		if place.kind == 'B' && len(place.beside) > 0 || place.kind == 'Z' && len(place.above) > 0 && len(places[i-1].beside) == 0 {
			out.WriteString(",")
			last += len(rust[last:]) - len(strings.TrimPrefix(rust[last:], ", "))
		}
		out.above(place, source)
		out.beside(place)
		for _, c := range place.below {
			out.startLine()
			out.WriteString(ownLines(c.rust("//")))
		}
	}
	out.WriteString(rust[last:])
	for _, c := range atEnd {
		out.startLine()
		out.blankLine()
		out.WriteString(c.rust("//"))
	}
	return out.String(), nil
}

func goComments(file *ast.File) []*goComment {
	docs := map[*ast.CommentGroup]token.Pos{}
	starts := map[token.Pos]bool{}
	document := func(doc *ast.CommentGroup, p token.Pos) {
		if doc != nil {
			docs[doc] = p
		}
	}
	ast.Inspect(file, func(n ast.Node) bool {
		switch n := n.(type) {
		case *ast.FuncDecl:
			starts[n.Pos()] = true
			document(n.Doc, n.Pos())
		case *ast.GenDecl:
			starts[n.Pos()] = true
			for _, spec := range n.Specs {
				starts[spec.Pos()] = true
				if !n.Lparen.IsValid() {
					document(n.Doc, spec.Pos())
				}
				switch spec := spec.(type) {
				case *ast.ValueSpec:
					document(spec.Doc, spec.Pos())
				case *ast.TypeSpec:
					document(spec.Doc, spec.Pos())
					switch body := ast.Unparen(spec.Type).(type) {
					case *ast.StructType:
						for _, f := range body.Fields.List {
							document(f.Doc, f.Pos())
						}
					case *ast.InterfaceType:
						for _, f := range body.Methods.List {
							document(f.Doc, f.Pos())
						}
					}
				}
			}
		}
		return true
	})
	document(file.Doc, file.Package)
	var comments []*goComment
	for _, group := range file.Comments {
		c := &goComment{doc: docs[group]}
		for _, line := range group.List {
			if starts[line.Slash] || strings.HasPrefix(line.Text, "//go2rust:") {
				continue
			}
			c.lines = append(c.lines, line)
		}
		if len(c.lines) == 0 {
			continue
		}
		c.from, c.to = c.lines[0].Pos(), c.lines[len(c.lines)-1].End()
		comments = append(comments, c)
	}
	return comments
}

func placeComments(comments []*goComment, places []*commentPlace, source goSource) []*goComment {
	var starts, extents []*commentPlace
	ending := map[int][]*commentPlace{}
	for _, place := range places {
		switch {
		case !source.holds(place.from) || !source.holds(place.to) || place.to < place.from:
		case place.startsSomething():
			starts = append(starts, place)
		default:
			extents = append(extents, place)
			line := source.line(place.to)
			ending[line] = append(ending[line], place)
		}
	}
	sort.SliceStable(starts, func(i, j int) bool { return starts[i].from < starts[j].from })
	sort.SliceStable(extents, func(i, j int) bool { return extents[i].from < extents[j].from })
	firstStartFrom := func(p token.Pos) int {
		return sort.Search(len(starts), func(i int) bool { return starts[i].from >= p })
	}
	var atEnd []*goComment
	for _, c := range comments {
		var beside *commentPlace
		for _, extent := range ending[source.line(c.from)] {
			if extent.to > c.from || strings.Trim(source.between(extent.to, c.from), " \t,;") != "" {
				continue
			}
			if beside == nil || extent.to > beside.to || extent.to == beside.to && extent.from <= beside.from {
				beside = extent
			}
		}
		if beside != nil {
			beside.beside = append(beside.beside, c)
			continue
		}
		var next *commentPlace
		if i := firstStartFrom(c.to); i < len(starts) {
			next = starts[i]
		}
		var around *commentPlace
		for i := sort.Search(len(extents), func(i int) bool { return extents[i].from > c.from }) - 1; i >= 0; i-- {
			if extents[i].to >= c.to {
				around = extents[i]
				break
			}
		}
		switch {
		case around != nil && (next == nil || next.from > around.to):
			own := firstStartFrom(around.from)
			before := firstStartFrom(c.from) - 1
			switch {
			case before >= 0 && starts[before].from > around.from, own == len(starts), starts[own].from != around.from:
				around.below = append(around.below, c)
			default:
				starts[own].above = append(starts[own].above, c)
			}
		case next != nil:
			next.above = append(next.above, c)
		default:
			atEnd = append(atEnd, c)
		}
	}
	return atEnd
}

func (out *rustText) above(place *commentPlace, source goSource) {
	if len(place.above) == 0 {
		return
	}
	out.startLine()
	for i, c := range place.above {
		if c.to <= place.from && (i > 0 || source.blankAbove(c.from)) {
			out.blankLine()
		}
		marker := "//"
		switch {
		case c.doc != place.from || c.fenced():
		case place.kind == 'D':
			marker = "///"
		case place.kind == 'H':
			marker = "//!"
		}
		text := c.rust(marker)
		if marker == "//" {
			text = ownLines(text)
		}
		out.WriteString(text)
	}
	last := place.above[len(place.above)-1]
	if place.kind == 'H' || last.to <= place.from && source.blankBetween(last.to, place.from) {
		out.WriteString("\n")
	}
}

func (out *rustText) beside(place *commentPlace) {
	for i, c := range place.beside {
		text := c.rust("//")
		if i == 0 && place.kind == 'B' {
			out.WriteString(" " + text)
			continue
		}
		written := out.Bytes()
		if i > 0 || place.kind == 'U' || !bytes.HasSuffix(written, []byte("\n")) {
			out.startLine()
			out.WriteString(text)
			continue
		}
		line := written[bytes.LastIndexByte(written[:len(written)-1], '\n')+1 : len(written)-1]
		if strings.TrimSpace(anyMark.ReplaceAllString(string(line), "")) == "" {
			out.WriteString(text)
			continue
		}
		out.Truncate(out.Len() - 1)
		out.WriteString(" " + text)
	}
}

func (c *goComment) bodies() []string {
	var bodies []string
	for _, line := range c.lines {
		if body, ok := strings.CutPrefix(line.Text, "//"); ok {
			bodies = append(bodies, rules.CommentText(strings.TrimRight(body, " \t\r")))
			continue
		}
		inner := strings.Split(strings.TrimSuffix(strings.TrimPrefix(line.Text, "/*"), "*/"), "\n")
		indent := sharedIndent(inner[1:])
		for i, body := range inner {
			if i > 0 {
				body = strings.TrimPrefix(body, indent)
			}
			body = strings.TrimRight(body, " \t\r")
			if body == "" && (i == 0 || i == len(inner)-1) {
				continue
			}
			if body != "" && !strings.HasPrefix(body, " ") && !strings.HasPrefix(body, "\t") {
				body = " " + body
			}
			bodies = append(bodies, rules.CommentText(body))
		}
	}
	return bodies
}

func sharedIndent(lines []string) string {
	shared, found := "", false
	for _, line := range lines {
		if strings.TrimSpace(line) == "" {
			continue
		}
		indent := line[:len(line)-len(strings.TrimLeft(line, " \t"))]
		if !found {
			shared, found = indent, true
		}
		for !strings.HasPrefix(indent, shared) {
			shared = shared[:len(shared)-1]
		}
	}
	return shared
}

func (c *goComment) fenced() bool {
	for _, body := range c.bodies() {
		if strings.HasPrefix(strings.TrimSpace(body), "```") {
			return true
		}
	}
	return false
}

func (c *goComment) rust(marker string) string {
	bodies := c.bodies()
	var b strings.Builder
	if marker == "//" {
		for _, body := range bodies {
			if rustDocMarker.MatchString(body) {
				body = " " + body
			}
			b.WriteString("//" + body + "\n")
		}
		return b.String()
	}
	texts, code := docLines(bodies)
	for i := 0; i < len(texts); i++ {
		switch {
		case goDirective.MatchString(bodies[i]):
			b.WriteString("//" + bodies[i] + "\n")
		case code[i]:
			end := i
			for end < len(texts) && code[end] {
				end++
			}
			indent := sharedIndent(texts[i:end])
			b.WriteString(marker + " ```text\n")
			for _, text := range texts[i:end] {
				b.WriteString(docLine(marker, strings.TrimPrefix(text, indent)))
			}
			b.WriteString(marker + " ```\n")
			i = end - 1
		default:
			b.WriteString(docLine(marker, texts[i]))
		}
	}
	return b.String()
}

func docLine(marker, text string) string {
	if text == "" {
		return marker + "\n"
	}
	return marker + " " + text + "\n"
}

func tabsAsSpaces(text string) string {
	const width = 4
	var b strings.Builder
	column := 0
	for _, r := range text {
		if r != '\t' {
			b.WriteRune(r)
			column++
			continue
		}
		spaces := width - column%width
		b.WriteString(strings.Repeat(" ", spaces))
		column += spaces
	}
	return b.String()
}

type docList struct {
	text, from, to int
}

func docLines(bodies []string) ([]string, []bool) {
	texts := make([]string, len(bodies))
	code := make([]bool, len(bodies))
	var list *docList
	last := -1
	for i, body := range bodies {
		text := tabsAsSpaces(strings.TrimPrefix(body, " "))
		indent := len(text) - len(strings.TrimLeft(text, " "))
		item := listItem.FindStringSubmatch(text)
		switch {
		case text == "":
			list = nil
		case item != nil && !docRule.MatchString(text) && (list != nil || indent < 4):
			list = list.next(indent, len(item[2]))
			text = strings.Repeat(" ", list.to) + item[2] + text[indent+len(item[2])+len(item[3]):]
			last = -1
		case list != nil && indent > 0:
			text = strings.Repeat(" ", list.text) + text[indent:]
		case indent < 4:
			list = nil
			last = -1
		default:
			code[i] = true
			for j := last + 1; last >= 0 && j < i; j++ {
				code[j] = true
			}
			last = i
		}
		texts[i] = text
	}
	return texts, code
}

func (l *docList) next(indent, marker int) *docList {
	to := indent
	switch {
	case l == nil:
	case indent == l.from:
		to = l.to
	case indent >= l.text+4:
		to = l.text
	}
	return &docList{text: to + marker, from: indent, to: to}
}
