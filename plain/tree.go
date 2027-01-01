package plain

import (
	"regexp"
	"slices"
	"strings"
)

type node struct {
	space, text, end string
	kids             []*node
}

var (
	lexeme  = regexp.MustCompile(`^b"(?:[^"\\]|\\.)*"|^(?:r#)?[\pL_][\pL\pN_\x{2068}]*|^[0-9](?:[\pL\pN_]|\.[0-9]|[eE]-)*|^"(?:[^"\\]|\\.)*"|^'(?:[^'\\]|\\.[^']*)'|^'[\pL_][\pL\pN_]*|^(?:\.\.=|::|->|=>|<<=|>>=|==|!=|<=|>=|&&|\|\||\.\.|[-+*/%&|^]=)|^[^\s]`)
	between = regexp.MustCompile(`^(?:\s+|//[^\n]*|/\*(?s:.*?)\*/\n?)`)
	word    = regexp.MustCompile(`^(?:r#)?[\pL_]`)
)

func parse(rust string) ([]*node, string) {
	top := &node{}
	open := []*node{top}
	space := ""
	for len(rust) > 0 {
		in := open[len(open)-1]
		if gap := between.FindString(rust); gap != "" {
			rust = rust[len(gap):]
			space += gap
			continue
		}
		t := rawText(rust)
		if t == "" {
			t = lexeme.FindString(rust)
		}
		rust = rust[len(t):]
		if (t == "<" || t == ">" && in.text != "<") && space != "" && strings.HasPrefix(rust, t+" ") {
			rust = rust[1:]
			t += t
		}
		angle := t == "<" && space == "" && len(in.kids) > 0 && slices.Contains(genericTypes, in.kids[len(in.kids)-1].text)
		switch {
		case t == "(" || t == "[" || t == "{" || angle:
			group := &node{space: space, text: t}
			in.kids = append(in.kids, group)
			open = append(open, group)
		case t == ")" || t == "]" || t == "}" || t == ">" && in.text == "<":
			in.end = space + t
			open = open[:len(open)-1]
		default:
			in.kids = append(in.kids, &node{space: space, text: t})
		}
		space = ""
	}
	return top.kids, space
}

var genericTypes = strings.Fields("Vec HashMap HashSet Option Result Rc Cell")

func isGroup(n *node) bool { return n.end != "" }

func write(b *strings.Builder, list []*node) {
	for i, n := range list {
		b.WriteString(n.space)
		text := n.text
		if isWholeSide(list, i) || isShiftCount(list, i) {
			if parts := number.FindStringSubmatch(text); parts != nil {
				text = parts[1]
			}
		}
		b.WriteString(text)
		if isGroup(n) {
			write(b, n.kids)
			b.WriteString(n.end)
		}
	}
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

func split(list []*node) [][]*node { return splitAt(list, ",") }

func splitAt(list []*node, separator string) [][]*node {
	var parts [][]*node
	start := 0
	for i, n := range list {
		if n.text == separator {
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
	return n.text != "" && (word.MatchString(n.text) || strings.ContainsAny(n.text[:1], `"'0123456789`)) && !slices.Contains(keywords, n.text)
}

func chainStart(list []*node) int {
	i := len(list)
	for i > 0 {
		for i > 1 && isGroup(list[i-1]) && (isGroup(list[i-2]) || isOperand(list[i-2]) || list[i-2].text == "!") {
			i--
		}
		if list[i-1].text == "!" {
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
