package plain

import (
	"slices"
	"strings"
)

var operators = strings.Fields("= == != < > <= >= && || << >> + - * / % & | ^ ! += -= *= /= %= &= |= ^= in")

func blockIn(list []*node, from int) int {
	first := from
	if matches(list[first:], "pub") {
		first++
	}
	item := first < len(list) && slices.Contains([]string{"fn", "impl", "struct"}, list[first].text)
	for i := from; i < len(list); i++ {
		if list[i].text == "{" && (item || i == 0 || !slices.Contains(operators, list[i-1].text)) {
			return i
		}
	}
	return len(list)
}

func labelled(list []*node) bool {
	return len(list) > 1 && strings.HasPrefix(list[0].text, "'") && list[1].text == ":"
}

var endsAtItsBlock = strings.Fields("{ if match while for loop fn pub impl struct")

func statements(list []*node) [][]*node {
	var all [][]*node
	for len(list) > 0 {
		first := 0
		for matches(list[first:], "#", "[") {
			first += 2
		}
		if labelled(list[first:]) {
			first += 2
		}
		end := slices.IndexFunc(list, func(n *node) bool { return n.text == ";" }) + 1
		if end == 0 {
			end = len(list)
		}
		if slices.Contains(endsAtItsBlock, list[first].text) {
			block := blockIn(list, first)
			for matches(list[min(block+1, len(list)):], "else") {
				block = blockIn(list, block+2)
			}
			end = min(end, block+1)
		}
		all = append(all, list[:end])
		list = list[end:]
	}
	return all
}

func branches(statement []*node) (blocks []*node, always bool) {
	if statement[0].text == "match" {
		arms := statement[blockIn(statement, 0)].kids
		for i, n := range arms {
			if n.text == "{" && arms[i-1].text == "=>" {
				blocks = append(blocks, n)
			}
		}
		return blocks, true
	}
	for i := 0; i < len(statement); i++ {
		i = blockIn(statement, i)
		if i < len(statement) {
			blocks = append(blocks, statement[i])
			always = i > 0 && statement[i-1].text == "else"
		}
	}
	return blocks, always
}

func diverges(statement []*node) bool {
	if labelled(statement) {
		if names(statement[2:], statement[0].text) {
			return false
		}
		statement = statement[2:]
	}
	switch {
	case len(statement) == 0:
		return false
	case slices.Contains([]string{"return", "break", "continue"}, statement[0].text), matches(statement, "unreachable", "!"):
		return true
	case statement[0].text == "{":
		return slices.ContainsFunc(statements(statement[0].kids), diverges)
	case statement[0].text == "if" || statement[0].text == "match":
		blocks, always := branches(statement)
		return always && !slices.ContainsFunc(blocks, func(n *node) bool { return !diverges([]*node{n}) })
	case statement[0].text == "loop":
		return !names(statement, "break")
	}
	return false
}

func returnsAtItsEnd(body *node) {
	all := statements(body.kids)
	if n := len(all); n > 1 && matches(all[n-1], "unreachable", "!") && diverges(all[n-2]) {
		body.end = all[n-1][0].space + body.end
		body.kids = body.kids[:len(body.kids)-len(all[n-1])]
		all = all[:n-1]
	}
	if len(all) == 0 {
		return
	}
	last := all[len(all)-1]
	switch last[0].text {
	case "{":
		returnsAtItsEnd(last[0])
	case "if", "match":
		blocks, _ := branches(last)
		for _, block := range blocks {
			returnsAtItsEnd(block)
		}
	case "return":
		value := last[1:]
		if n := len(value); n > 0 && value[n-1].text == ";" {
			body.end = value[n-1].space + body.end
			value = value[:n-1]
		}
		if len(value) == 0 {
			body.end = last[0].space + body.end
		} else if slices.Contains(endsAtItsBlock, value[0].text) {
			return
		} else {
			value[0].space = last[0].space + value[0].space
		}
		body.kids = append(body.kids[:len(body.kids)-len(last)], value...)
	}
}

func tidied(list []*node) []*node {
	var out []*node
	for i, n := range list {
		written := isWrittenGroup(list, i)
		n.kids = tidied(n.kids)
		switch {
		case n.text == "fn":
			if body := blockIn(list, i); body < len(list) {
				block := list[body]
				returnsAtItsEnd(block)
				if value := madeAndGiven(block); value != nil {
					last := len(block.kids) - 1
					value[0].space = block.kids[0].space + value[0].space
					block.end = block.kids[last-1].space + block.kids[last].space + block.end
					block.kids = value
				}
			}
		case madeAndGiven(n) != nil && (standsAlone(list, i) || i > 0 && slices.Contains(operators, list[i-1].text)):
			made := madeAndGiven(n)
			made[0].space = n.space + n.kids[0].space + made[0].space
			if !standsAlone(list, i) {
				made = operand(made)
			}
			out = append(out, made...)
			continue
		case isSpare(list, i) || groupsNothing(list, i) && (!written || weakest(n.kids) == whole):
			n.kids[0].space = n.space + n.kids[0].space
			out = append(out, n.kids...)
			continue
		}
		out = append(out, n)
	}
	return out
}

func madeAndGiven(n *node) []*node {
	last := len(n.kids) - 1
	if n.text != "{" || last < 5 || n.kids[last-1].text != ";" || len(statements(n.kids)) != 2 {
		return nil
	}
	name := n.kids[last].text
	switch {
	case matches(n.kids, "let", name, "="):
		return n.kids[3 : last-1]
	case matches(n.kids, "let", "mut", name, "="):
		return n.kids[4 : last-1]
	}
	return nil
}

func isSpare(list []*node, i int) bool {
	n := list[i]
	if n.text != "(" || len(n.kids) == 0 || n.end != ")" || slices.ContainsFunc(n.kids, func(kid *node) bool {
		return kid.text == "," || kid.text == "{" && i > 0 && (list[i-1].text == "if" || list[i-1].text == "while")
	}) {
		return false
	}
	return standsAlone(list, i)
}

func standsAlone(list []*node, i int) bool {
	before := i == 0 || list[i-1].text == "{" || slices.Contains([]string{"=", ":", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", ",", ";", "return", "if", "while", "in", "match"}, list[i-1].text)
	after := i == len(list)-1 || slices.Contains([]string{";", ",", "{"}, list[i+1].text)
	return before && after
}
