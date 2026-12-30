package plain

import (
	"math"
	"regexp"
	"slices"
	"strconv"
	"strings"

	"go2rust/rules"
)

type node struct {
	space, text, end string
	value, of        string
	kids             []*node

	copied, literal, joins, fromMap, divides, loose, index, field, changes, mutable bool
}

var (
	lexeme  = regexp.MustCompile(`^(?:r#)?[\pL_][\pL\pN_]*|^0x[\pL\pN_]+|^[0-9](?:[eE][-+]|[\pL\pN_]|\.[0-9])*|^"(?:[^"\\]|\\.)*"|^b?'(?:[^'\\]|\\.[^']*)'|^'[\pL_][\pL\pN_]*|^(?:\.\.=|::|->|=>|==|!=|<=|>=|&&|\|\||\.\.|[-+*/%&|^]=)|^[^\s]`)
	between = regexp.MustCompile(`^(?:\s+|//[^\n]*|/\*(?s:.*?)\*/\n?)`)
	comment = regexp.MustCompile("^/\\*\x01[CDHTU]")
	word    = regexp.MustCompile(`^(?:r#)?[\pL_]`)

	typedNumber = regexp.MustCompile(`[iu](?:8|16|32|64|size)$|^[0-9][^x]*f(?:32|64)$`)
)

func parse(rust string) ([]*node, string) {
	top := &node{}
	open := []*node{top}
	space := ""
	for len(rust) > 0 {
		in := open[len(open)-1]
		if gap := between.FindString(rust); gap != "" {
			rust = rust[len(gap):]
			last := func() *node { return in.kids[len(in.kids)-1] }
			mark := strings.TrimSuffix(gap, "\n")
			switch mark {
			case rules.CopyMark:
				last().copied = true
			case rules.TextMark:
				last().joins = true
			case rules.MapMark:
				last().fromMap = true
			case rules.FieldMark:
				last().field = true
			case rules.DivideMark:
				in.divides = true
			default:
				if of, found := rules.MarkedType(mark); found {
					in.of = of
					continue
				}
				if value, found := rules.MarkedValue(mark); found {
					last().value = value
					last().literal = !isGroup(last()) && value[0] == '"'
					continue
				}
				if !strings.HasPrefix(gap, "/*\x01") || comment.MatchString(gap) {
					space += gap
				}
			}
			continue
		}
		t := rules.RawText(rust)
		if t == "" {
			t = lexeme.FindString(rust)
		}
		rust = rust[len(t):]
		switch t {
		case "(", "[", "{":
			group := &node{space: space, text: t}
			in.kids = append(in.kids, group)
			open = append(open, group)
		case ")", "]", "}":
			in.end = space + t
			open = open[:len(open)-1]
		default:
			in.kids = append(in.kids, &node{space: space, text: t})
		}
		space = ""
	}
	return top.kids, space
}

func isText(n *node) bool { return strings.HasPrefix(n.text, `"`) || rules.RawText(n.text) != "" }

func isWord(n *node) bool { return word.MatchString(n.text) && !isText(n) }

func isGroup(n *node) bool { return n.text == "(" || n.text == "[" || n.text == "{" }

func write(b *strings.Builder, list []*node) {
	for _, n := range list {
		b.WriteString(n.space)
		if n.field && (n.literal || n.copied) {
			b.WriteString(n.text + ": ")
		}
		if n.literal && n.text == `""` {
			b.WriteString("String::new()")
			continue
		}
		if n.mutable {
			b.WriteString("mut ")
		}
		b.WriteString(n.text)
		if isGroup(n) {
			write(b, n.kids)
			b.WriteString(n.end)
		}
		switch {
		case n.literal:
			b.WriteString(".to_string()")
		case n.copied:
			b.WriteString(".clone()")
		}
	}
}

func code(pattern string, holes ...[]*node) []*node {
	list, _ := parse(pattern)
	return fill(list, &holes)
}

func fill(list []*node, holes *[][]*node) []*node {
	var out []*node
	for _, n := range list {
		if n.text == "$" {
			for i, hole := range (*holes)[0] {
				if i == 0 && hole.space == "" {
					hole.space = n.space
				}
				out = append(out, hole)
			}
			*holes = (*holes)[1:]
			continue
		}
		n.kids = fill(n.kids, holes)
		out = append(out, n)
	}
	return out
}

func matches(list []*node, texts ...string) bool {
	if len(list) < len(texts) {
		return false
	}
	for i, text := range texts {
		if text != "" && list[i].text != text {
			return false
		}
	}
	return true
}

func split(list []*node) [][]*node {
	var parts [][]*node
	start, types := 0, 0
	for i, n := range list {
		switch {
		case n.text == "<" && (types > 0 || i > 0 && list[i-1].text == "::"):
			types++
		case n.text == ">" && types > 0:
			types--
		case n.text == "," && types == 0:
			parts = append(parts, list[start:i])
			start = i + 1
		}
	}
	if start < len(list) {
		parts = append(parts, list[start:])
	}
	return parts
}

var keywords = strings.Fields("as break const continue else fn for if impl in let loop match mod mut pub return struct type use while")

func isOperand(n *node) bool {
	return (isWord(n) || isText(n) || strings.ContainsAny(n.text[:1], `"'0123456789`)) && !slices.Contains(keywords, n.text)
}

func isMacro(list []*node) bool {
	n := len(list)
	return n > 1 && list[n-1].text == "!" && isOperand(list[n-2])
}

func chainStart(list []*node) int {
	i := len(list)
	for i > 0 {
		for i > 1 && isGroup(list[i-1]) && (isGroup(list[i-2]) || isOperand(list[i-2]) || isMacro(list[:i-1])) {
			i--
		}
		if isMacro(list[:i]) {
			i--
		}
		i--
		if i < 2 || list[i-1].text != "." && list[i-1].text != "::" {
			return i
		}
		i--
	}
	return i
}

func operandEnd(list []*node, i int) int {
	for i < len(list) && strings.Contains("&!-*", list[i].text) {
		i++
	}
	for i++; i < len(list); i++ {
		switch {
		case list[i].text == "(" || list[i].text == "[":
		case matches(list[i:], "!", "(") || matches(list[i:], "!", "["):
			i++
		case i+1 < len(list) && (list[i].text == "." || list[i].text == "::"):
			i++
		default:
			return i
		}
	}
	return i
}

func atom(list []*node) []*node {
	if len(list) == 1 || chainStart(list) == 0 {
		return list
	}
	return []*node{{space: " ", text: "(", kids: list, end: ")"}}
}

func operand(list []*node) []*node {
	if operandEnd(list, 0) == len(list) {
		return list
	}
	return atom(list)
}

func bare(list []*node) []*node {
	for len(list) == 1 && list[0].text == "(" && len(split(list[0].kids)) == 1 {
		list = list[0].kids
	}
	return list
}

func borrow(list []*node) []*node {
	if len(list) == 0 {
		return list
	}
	last := list[len(list)-1]
	last.copied, last.literal = false, false
	if len(list) == 1 && last.text == "(" {
		borrow(last.kids)
	}
	return list
}

func isNumber(list []*node) bool {
	if matches(list, "-") {
		list = list[1:]
	}
	return len(list) == 1 && strings.ContainsAny(list[0].text[:1], "0123456789")
}

func isUntyped(list []*node) bool {
	counts := false
	for _, n := range list {
		switch {
		case n.text == "<" || n.text == ">":
			counts = true
		case n.text == "|" || n.text == "^" || n.text == "&":
			counts = false
		case counts || strings.Contains("+-*/%!", n.text):
		case n.text == "(" && isUntyped(n.kids):
		case !isNumber([]*node{n}) || typedNumber.MatchString(n.text):
			return false
		}
	}
	return len(list) > 0
}

func typed(list []*node, of string) []*node {
	if !isUntyped(list) {
		return list
	}
	first := list
	for !isNumber(first[:1]) {
		if isGroup(first[0]) {
			first = first[0].kids
		} else {
			first = first[1:]
		}
	}
	first[0].text += of
	return list
}

func isLowest(list []*node, of string) bool {
	if !matches(list, "-") {
		return false
	}
	n, err := strconv.ParseInt("-"+strings.TrimSuffix(list[1].text, of), 0, 64)
	bits := map[string]int{"i8": 8, "i16": 16, "i32": 32}[of]
	return err != nil || n == math.MinInt64 || bits > 0 && n == -1<<(bits-1)
}

func isLiteral(list []*node) bool { return len(list) == 1 && list[0].literal }

func valueOf(list []*node) string {
	if len(list) != 1 {
		return ""
	}
	return list[0].value
}

func writtenOut(list []*node) (string, bool) {
	value := valueOf(list)
	return value, value != "" && !isWord(list[0])
}

func textOf(value string) (string, bool) {
	if !strings.HasPrefix(value, `"`) {
		return value, false
	}
	text, err := strconv.Unquote(value)
	return text, err == nil
}
