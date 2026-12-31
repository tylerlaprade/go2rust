package plain

import (
	"regexp"
	"slices"
	"strings"
	"unicode"
)

var number = regexp.MustCompile(`^([0-9]+)([iu])(8|16|32|64|size)$`)

type program struct {
	files [][]*node
}

func somewhere(at func(list []*node, i int) bool) func(*program) bool {
	var within func(list []*node) bool
	within = func(list []*node) bool {
		for i, n := range list {
			if at(list, i) || within(n.kids) {
				return true
			}
		}
		return false
	}
	return func(p *program) bool { return slices.ContainsFunc(p.files, within) }
}

func joined(list []*node) string {
	var b strings.Builder
	for _, n := range list {
		b.WriteString(n.text + joined(n.kids))
		if isGroup(n) {
			b.WriteString(n.end[len(n.end)-1:])
		}
	}
	return b.String()
}

func has(list []*node, text string) bool {
	return slices.ContainsFunc(list, func(n *node) bool { return n.text == text })
}

func rangeLoop(list []*node, i int) bool {
	return list[i].text == "for" && slices.ContainsFunc(list[i:blockIn(list, i)], func(n *node) bool { return n.text == "in" })
}

func isEquality(text string) bool { return text == "==" || text == "!=" }

func isComparison(text string) bool {
	return slices.Contains([]string{"==", "!=", "<", "<=", ">", ">="}, text)
}

func joinsTwo(list []*node, i int) bool {
	return i > 0 && i+1 < len(list) && (isOperand(list[i-1]) || isGroup(list[i-1]))
}

type arm struct {
	pattern []*node
	body    *node
}

func arms(list []*node, i int) []arm {
	if list[i].text != "match" {
		return nil
	}
	var all []arm
	start := 0
	kids := list[blockIn(list, i)].kids
	for j, n := range kids {
		if n.text == "=>" {
			all = append(all, arm{kids[start:j], kids[j+1]})
			start = j + 2
		}
	}
	return all
}

func (p *program) matchesOnNames() bool {
	return somewhere(func(list []*node, i int) bool {
		return slices.ContainsFunc(arms(list, i), func(a arm) bool {
			return slices.ContainsFunc(a.pattern, func(n *node) bool { return isConstantName(n.text) })
		})
	})(p)
}

func isConstantName(text string) bool {
	return word.MatchString(text) && strings.ContainsFunc(text, unicode.IsUpper) && !strings.ContainsFunc(text, unicode.IsLower)
}

func (p *program) calculates() bool {
	return somewhere(func(list []*node, i int) bool {
		switch text := list[i].text; text {
		case "+", "+=":
			return !matches(list[i+1:], "&") && !strings.HasPrefix(list[i+1].text, `"`)
		case "-=", "*=":
			return true
		case "*":
			return joinsTwo(list, i)
		case "-":
			return joinsTwo(list, i) || !unicode.IsDigit(firstLetter(list[i+1].text))
		}
		return false
	})(p)
}

func firstLetter(name string) rune {
	for _, r := range strings.TrimLeft(strings.TrimPrefix(name, "r#"), "_") {
		return r
	}
	return 0
}
