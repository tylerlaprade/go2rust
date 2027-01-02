package plain

import (
	"regexp"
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
		switch {
		case t == "(" || t == "[" || t == "{":
			group := &node{space: space, text: t}
			in.kids = append(in.kids, group)
			open = append(open, group)
		case t == ")" || t == "]" || t == "}":
			in.end = space + t
			open = open[:len(open)-1]
		default:
			in.kids = append(in.kids, &node{space: space, text: t})
		}
		space = ""
	}
	return top.kids, space
}

func isGroup(n *node) bool { return n.end != "" }

func write(b *strings.Builder, list []*node) {
	for _, n := range list {
		b.WriteString(n.space)
		b.WriteString(n.text)
		if isGroup(n) {
			write(b, n.kids)
			b.WriteString(n.end)
		}
	}
}
