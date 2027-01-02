package plain

import (
	"slices"
	"strings"
)

type variable struct {
	name          string
	mut, at       *node
	read, changed bool
}

type scope struct {
	all, open []*variable
}

const surelyMut = "mut mut "

var changers = strings.Fields("push pop extend extend_from_slice entry insert remove append scan isize read_line write_all flush get_mut values_mut chunks_mut")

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
			v := &variable{name: n.text, mut: mut, at: n, changed: certain}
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

func (s *scope) walk(list []*node) {
	for i := 0; i < len(list); {
		block := blockIn(list, i)
		switch n := list[i]; {
		case isText(n.text):
			for _, v := range s.open {
				if strings.Contains(n.text, "{"+unmarked(v.name)+"}") || strings.Contains(n.text, "{"+unmarked(v.name)+":") {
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
			parameters := i + slices.IndexFunc(list[i:], func(n *node) bool { return n.text == "(" })
			for _, parameter := range split(list[parameters].kids) {
				s.declare(parameter)
			}
			s.inside(list[block].kids)
			s.open = s.open[:open]
			i = block + 1
		case matches(list[i:], "if", "let"), matches(list[i:], "while", "let"):
			open := len(s.open)
			for _, test := range splitAt(list[i+1:block], "&&") {
				equals := slices.IndexFunc(test, func(n *node) bool { return n.text == "=" })
				s.walk(test[equals+1:])
				if equals > 0 {
					s.declare(test[1:equals])
				}
			}
			s.inside(list[block].kids)
			s.open = s.open[:open]
			i = block + 1
		case matches(list[i:], "Ok", "(", "=>", "{"), matches(list[i:], "Err", "(", "=>", "{"):
			open := len(s.open)
			s.declare(list[i+1].kids)
			s.inside(list[i+3].kids)
			s.open = s.open[:open]
			i += 4
		case n.text == "let":
			statement := statements(list[i:])[0]
			equals := slices.IndexFunc(statement, func(n *node) bool { return n.text == "=" })
			s.walk(statement[equals+1:])
			s.declare(statement[1:max(1, equals)])
			i += len(statement)
		case rangeLoop(list, i):
			in := i + slices.IndexFunc(list[i:], func(n *node) bool { return n.text == "in" })
			s.walk(list[in+1 : block])
			open := len(s.open)
			s.declare(list[i+1 : in])
			s.inside(list[block].kids)
			s.open = s.open[:open]
			i = block + 1
		case n.text == "while" || n.text == "loop":
			s.inside(list[i+1 : block+1])
			i = block + 1
		case n.text == "|" && (i == 0 || list[i-1].text == ","):
			end := i + 1 + slices.IndexFunc(list[i+1:], func(n *node) bool { return n.text == "|" })
			s.declare(list[i+1 : end])
			i = end + 1
		case n.text == "(" && i+1 < len(list) && list[i+1].text == "=" && len(split(n.kids)) > 1:
			end := i + len(statements(list[i:])[0])
			s.walk(list[i+2 : end])
			for _, place := range split(n.kids) {
				s.place(place, true)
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
				s.place(list[i:end], true)
				i = last
				continue
			}
			s.place(list[i:end], false)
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

func (s *scope) place(chain []*node, assigned bool) {
	if matches(chain, "*") {
		s.walk(chain[1:])
		return
	}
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
	if assigned {
		v.changed = true
	} else {
		v.read = true
	}
}

func settled(list []*node) []*node {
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
	return withoutCounters(list, unread)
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
