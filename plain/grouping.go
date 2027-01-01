package plain

import (
	"slices"
	"strings"
)

const (
	ungroupable = iota
	either
	both
	comparison
	bitOr
	bitXor
	bitAnd
	shift
	addition
	product
	cast
	prefixed
	whole
)

var strengths = map[string]int{
	"||": either, "&&": both,
	"==": comparison, "!=": comparison, "<": comparison, "<=": comparison, ">": comparison, ">=": comparison,
	"|": bitOr, "^": bitXor, "&": bitAnd, "<<": shift, ">>": shift,
	"+": addition, "-": addition, "*": product, "/": product, "%": product, "as": cast,
}

func strength(list []*node, i int) int {
	if isGroup(list[i]) || !joinsTwo(list, i) || isPatternBar(list, i) || boundsTypes(list, i) {
		return ungroupable
	}
	return strengths[list[i].text]
}

func isPatternBar(list []*node, i int) bool {
	if list[i].text != "|" {
		return false
	}
	for next := i + 1; next < len(list) && !isGroup(list[next]); next++ {
		if list[next].text == "=>" {
			return true
		}
	}
	for start := i - 1; start >= 0; start-- {
		if list[start].text == "|" {
			return start == 0 || slices.Contains([]string{",", "move", "="}, list[start-1].text)
		}
	}
	return false
}

func boundsTypes(list []*node, i int) bool {
	switch list[i].text {
	case "<":
		return list[i-1].text == "::"
	case ">":
		for start := i - 1; start > 0; start-- {
			if list[start].text == "<" {
				return list[start-1].text == "::" || isPrefix(list[start-1]) || isBoundary(list[start-1])
			}
		}
		return list[0].text == "<"
	}
	return false
}

func isBoundary(n *node) bool {
	return isAssignment(n.text) || slices.Contains(strings.Fields("; , : => .. ..= {"), n.text) || slices.Contains(keywords, n.text) && n.text != "as" && n.text != "mut"
}

func sides(list []*node, i int) (left, right []*node) {
	own := strength(list, i)
	start, end := i, i+1
	for start > 0 {
		other := strength(list, start-1)
		if other != ungroupable && other < own || other == ungroupable && (isBoundary(list[start-1]) || strings.HasPrefix(list[start-1].text, "|")) {
			break
		}
		start--
	}
	for end < len(list) {
		other := strength(list, end)
		if other != ungroupable && other <= own || isBoundary(list[end]) {
			break
		}
		end++
	}
	return list[start:i], list[i+1 : end]
}

func weakest(list []*node) int {
	found := whole
	for i, n := range list {
		own := strength(list, i)
		switch {
		case own != ungroupable:
			found = min(found, own)
		case isBoundary(n) || strings.HasPrefix(n.text, "|"):
			return ungroupable
		}
	}
	switch {
	case found != whole:
		return found
	case operandEnd(list, 0) != len(list):
		return ungroupable
	case isPrefix(list[0]):
		return prefixed
	}
	return whole
}

func isPrefix(n *node) bool { return slices.Contains([]string{"-", "!", "*", "&"}, n.text) }

func isCall(list []*node, i int) bool {
	return i > 0 && (isGroup(list[i-1]) || isOperand(list[i-1]) || boundsTypes(list, i-1) || i > 1 && list[i-1].text == "!" && isOperand(list[i-2]))
}

func mixesBits(a, b int) bool {
	bits := func(s int) bool { return s >= bitOr && s <= shift }
	numbers := func(s int) bool { return s == addition || s == product }
	return bits(a) && numbers(b) || numbers(a) && bits(b)
}

func lendsLiteral(list []*node, i int) bool {
	kids := list[i].kids
	fields := len(kids) - 1
	if i == 0 || list[i-1].text != "&" || i+1 < len(list) && list[i+1].text != "," || fields == 0 || kids[fields].text != "{" {
		return false
	}
	named := func(n *node) bool { return isOperand(n) || n.text == "::" }
	opensBlock := func(n *node) bool { return slices.Contains([]string{"if", "while", "match", "for"}, n.text) }
	return !slices.ContainsFunc(kids[:fields], func(n *node) bool { return !named(n) }) && !slices.ContainsFunc(list[:i], opensBlock)
}

func groupsNothing(list []*node, i int) bool {
	n := list[i]
	if n.text != "(" || len(n.kids) == 0 || n.end != ")" || isCall(list, i) {
		return false
	}
	if lendsLiteral(list, i) {
		return true
	}
	inside := weakest(n.kids)
	if inside == ungroupable {
		return false
	}
	if i > 0 {
		before := strength(list, i-1)
		switch {
		case before != ungroupable:
			if before >= inside || mixesBits(before, inside) {
				return false
			}
		case isPrefix(list[i-1]):
			if inside != whole {
				return false
			}
		case !isBoundary(list[i-1]) && !strings.HasPrefix(list[i-1].text, "|"):
			return false
		}
	}
	if i+1 == len(list) {
		return true
	}
	next := list[i+1].text
	after := strength(list, i+1)
	switch {
	case after != ungroupable:
		endsInType := len(n.kids) > 1 && n.kids[len(n.kids)-2].text == "as"
		return after <= inside && (after != comparison || inside != comparison) && !mixesBits(after, inside) && !(endsInType && strings.HasPrefix(next, "<"))
	case next == "." || next == "[" || next == "?":
		return inside == whole
	}
	return isBoundary(list[i+1])
}

func isWrittenGroup(list []*node, i int) bool {
	n := list[i]
	return n.text == "(" && len(n.kids) == 1 && n.kids[0].text == "(" && !isCall(list, i)
}

func isWholeSide(list []*node, i int) bool {
	ends := func(n *node) bool {
		return isBoundary(n) || strengths[n.text] != ungroupable && strengths[n.text] <= comparison
	}
	first := i
	if first > 0 && list[first-1].text == "-" && strength(list, first-1) == ungroupable {
		first--
	}
	return (first == 0 || ends(list[first-1])) && (i+1 == len(list) || ends(list[i+1])) &&
		(first > 0 && isComparison(list[first-1].text) || i+1 < len(list) && isComparison(list[i+1].text))
}

func isShiftCount(list []*node, i int) bool {
	return i > 0 && strength(list, i-1) == shift && (i+1 == len(list) || list[i+1].text != "." && list[i+1].text != "as")
}
