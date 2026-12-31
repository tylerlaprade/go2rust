package plain

import (
	"slices"
	"strings"
	"unicode"
)

type variable struct {
	name                            string
	mut, at                         *node
	loops                           int
	read, changed, partly, mayWaste bool
}

type scope struct {
	all, open []*variable
	loops     int
}

const surelyMut = "mut mut "

var changers = strings.Fields("push extend entry insert remove append scan")

func isAssignment(text string) bool {
	return strings.HasSuffix(text, "=") && !slices.Contains([]string{"==", "!=", "<=", ">=", "..="}, text)
}

func (s *scope) declare(pattern []*node) {
	var mut *node
	certain := false
	for i, n := range pattern {
		switch {
		case n.text == ":":
			return
		case n.text == "mut" && mut != nil:
			certain = true
			n.space, n.text = "", ""
			continue
		case n.text == "mut":
			mut, certain = n, i > 0 && pattern[i-1].text == "&" && matches(pattern[i+1:], "self")
			continue
		case isGroup(n):
			s.declare(n.kids)
		case matches(pattern[i+1:], "("):
			continue
		case word.MatchString(n.text) && n.text != "_" && !slices.Contains(keywords, n.text):
			v := &variable{name: n.text, mut: mut, at: n, loops: s.loops, changed: certain}
			s.all = append(s.all, v)
			s.open = append(s.open, v)
		}
		mut, certain = nil, false
	}
}

func (s *scope) inside(list []*node) {
	open := len(s.open)
	s.walk(list)
	s.open = s.open[:open]
}

func (s *scope) repeated(list []*node) {
	s.loops++
	s.inside(list)
	s.loops--
}

func (s *scope) walk(list []*node) {
	for i := 0; i < len(list); {
		block := blockIn(list, i)
		switch n := list[i]; {
		case strings.HasPrefix(n.text, `"`):
			for _, v := range s.open {
				if strings.Contains(n.text, "{"+v.name+"}") || strings.Contains(n.text, "{"+v.name+":") {
					v.read = true
				}
			}
			i++
		case n.text == "struct" || n.text == "const" || n.text == "use" || n.text == "mod":
			i += len(statements(list[i:])[0])
		case n.text == "impl":
			s.inside(list[block].kids)
			i = block + 1
		case n.text == "fn":
			open := len(s.open)
			for _, parameter := range split(list[i+2].kids) {
				s.declare(parameter)
			}
			s.inside(list[block].kids)
			s.open = s.open[:open]
			i = block + 1
		case matches(list[i:], "if", "let", "Some", "(", "="), matches(list[i:], "if", "let", "Err", "(", "="):
			s.walk(list[i+5 : block])
			open := len(s.open)
			s.declare(list[i+3].kids)
			s.inside(list[block].kids)
			s.open = s.open[:open]
			i = block + 1
		case n.text == "let":
			statement := statements(list[i:])[0]
			equals := slices.IndexFunc(statement, func(n *node) bool { return n.text == "=" })
			s.walk(statement[equals+1:])
			before := len(s.all)
			s.declare(statement[1:max(1, equals)])
			if len(s.all) == before+1 && equals >= 0 && equals+1 < len(statement) {
				value := statement[equals+1:]
				s.all[before].at.literal = unicode.IsDigit(firstLetter(value[0].text)) || matches(value, "-") || matches(value, "", "::", "MAX") || matches(value, "", "::", "MIN")
			}
			i += len(statement)
		case rangeLoop(list, i):
			in := i + slices.IndexFunc(list[i:], func(n *node) bool { return n.text == "in" })
			s.walk(list[in+1 : block])
			open := len(s.open)
			s.declare(list[i+1 : in])
			s.repeated(list[block].kids)
			s.open = s.open[:open]
			i = block + 1
		case n.text == "while" || n.text == "loop":
			s.repeated(list[i+1 : block+1])
			i = block + 1
		case n.text == "|" && (i == 0 || list[i-1].text == ","):
			end := i + 1 + slices.IndexFunc(list[i+1:], func(n *node) bool { return n.text == "|" })
			s.declare(list[i+1 : end])
			i = end + 1
		case n.text == "(" && i+1 < len(list) && list[i+1].text == "=":
			end := i + len(statements(list[i:])[0])
			s.walk(list[i+2 : end])
			for _, place := range split(n.kids) {
				s.place(place, "=")
			}
			i = end
		case isGroup(n):
			s.inside(n.kids)
			i++
		case matches(list[i:], "&", "mut", ""):
			if v := s.named(list, i+2); v != nil {
				v.changed = true
				v.read = true
			}
			i += 2
		case s.named(list, i) != nil:
			end := chainEnd(list, i)
			if end < len(list) && isAssignment(list[end].text) {
				last := i + len(statements(list[i:])[0])
				s.walk(list[end+1 : last])
				op := list[end].text
				if op == "=" && end == i+1 && matches(list[end+1:], n.text, "+") {
					op = "replace"
				}
				s.place(list[i:end], op)
				i = last
				continue
			}
			s.place(list[i:end], "")
			i = end
		default:
			i++
		}
	}
}

func chainEnd(list []*node, i int) int {
	for i++; i < len(list); i++ {
		if list[i].text == "." {
			i++
		} else if list[i].text != "[" && list[i].text != "(" {
			break
		}
	}
	return i
}

func (s *scope) named(list []*node, i int) *variable {
	if i > 0 && (list[i-1].text == "." || list[i-1].text == "::") || i+1 < len(list) && slices.Contains([]string{":", "::", "(", "!"}, list[i+1].text) {
		return nil
	}
	for _, v := range slices.Backward(s.open) {
		if v.name == list[i].text {
			return v
		}
	}
	return nil
}

func (s *scope) place(chain []*node, assigned string) {
	v := s.named(chain, 0)
	for i, n := range chain {
		if isGroup(n) {
			s.inside(n.kids)
		}
		if v != nil && i > 0 && chain[i-1].text == "." && slices.Contains(changers, n.text) {
			v.changed = true
		}
	}
	if v == nil {
		return
	}
	chain[0].literal = v.at.literal
	if assigned == "" {
		v.read = true
		return
	}
	v.changed = true
	whole := assigned == "=" && len(chain) == 1
	v.mayWaste = v.mayWaste || assigned != "replace" && s.loops == v.loops
	v.partly = v.partly || !whole && assigned == "="
}

func settled(list []*node) ([]*node, []*variable) {
	s := &scope{}
	s.walk(list)
	unread := map[*node]bool{}
	for _, v := range s.all {
		if v.mut != nil && !v.changed {
			v.at.space, v.mut.text = v.mut.space, ""
			v.mut.space = ""
		}
		unread[v.at] = !v.read && !v.changed
	}
	list = withoutCounters(list, unread)
	return list, slices.DeleteFunc(s.all, func(v *variable) bool { return v.at.text == "_" })
}

func withoutCounters(list []*node, unread map[*node]bool) []*node {
	var out []*node
	for i := 0; i < len(list); i++ {
		n := list[i]
		n.kids = withoutCounters(n.kids, unread)
		out = append(out, n)
		if !rangeLoop(list, i) {
			continue
		}
		pattern, over := list[i+1], list[i+3:blockIn(list, i)]
		for _, name := range slices.Concat(pattern.kids, []*node{pattern}) {
			if unread[name] {
				name.text = "_"
			}
		}
		names := split(pattern.kids)
		if len(names) != 2 || names[0][0].text != "_" {
			continue
		}
		counted := len(over) - 3
		switch {
		case matches(over, "(", ".", "zip", "(") && len(over) == 4:
			over = over[3].kids
		case counted > 0 && matches(over[counted:], ".", "enumerate", "("):
			over = over[:counted]
		default:
			continue
		}
		over[0].space = " "
		names[1][0].space = " "
		out = append(append(append(out, names[1]...), list[i+2]), over...)
		i = blockIn(list, i) - 1
	}
	return out
}
