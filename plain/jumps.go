package plain

import (
	"slices"
	"strings"
	"unicode"
)

func isLoopWord(n *node) bool {
	return n.text == "while" || n.text == "for" || n.text == "loop"
}

func withoutLabeledBodies(list []*node) []*node {
	var out []*node
	for i := 0; i < len(list); i++ {
		n := list[i]
		if isLoopWord(n) {
			if at := blockIn(list, i); at < len(list) {
				name := ""
				if i > 1 && labelled(list[i-2:]) {
					name = list[i-2].text
				}
				if made := continuesInPlace(list[at], name); made != "" && name == "" {
					out = append(out, &node{space: n.space, text: made}, &node{text: ":"})
					n.space = " "
				}
			}
		}
		n.kids = withoutLabeledBodies(n.kids)
		out = append(out, n)
	}
	return out
}

func continuesInPlace(body *node, loop string) string {
	if !labelled(body.kids) || len(body.kids) < 3 || body.kids[2].text != "{" {
		return ""
	}
	label, block, step := body.kids[0].text, body.kids[2], body.kids[3:]
	if !strings.HasPrefix(label, "'body_") && !strings.HasSuffix(label, "_body") {
		return ""
	}
	if len(step) > 0 && (!isPlainStep(step) || declares(block.kids, step[0].text)) {
		return ""
	}
	if loop == "" {
		loop = strings.Replace(strings.TrimSuffix(label, "_body"), "'body_", "'loop_", 1)
	}
	block.kids = continued(block.kids, label, loop, step)
	if slices.ContainsFunc(statements(block.kids), diverges) {
		for _, n := range step {
			block.end = n.space + block.end
		}
		step = nil
	}
	end := strings.TrimSuffix(block.end, "}")
	kids := append(block.kids, step...)
	if len(block.kids) > 0 {
		kids[0].space = body.kids[0].space + block.space + kids[0].space
	} else {
		end = body.kids[0].space + block.space + end
	}
	if len(step) > 0 {
		step[0].space = end + step[0].space
	} else {
		body.end = end + body.end
	}
	body.kids = kids
	return loop
}

func isPlainStep(step []*node) bool {
	return len(step) == 4 && word.MatchString(step[0].text) && (step[1].text == "+=" || step[1].text == "-=") &&
		!isGroup(step[2]) && !strings.ContainsFunc(number.ReplaceAllString(step[2].text, ""), unicode.IsLower) && step[3].text == ";"
}

func declares(list []*node, name string) bool {
	for i, n := range list {
		end := ""
		switch n.text {
		case "let":
			end = "="
		case "for":
			end = "in"
		}
		for _, part := range list[i:] {
			if end == "" || part.text == end || part.text == ";" {
				break
			}
			if part.text == name || names(part.kids, name) {
				return true
			}
		}
		if declares(n.kids, name) {
			return true
		}
	}
	return false
}

func continued(list []*node, label, loop string, step []*node) []*node {
	var out []*node
	for i := 0; i < len(list); i++ {
		n := list[i]
		n.kids = continued(n.kids, label, loop, step)
		if !matches(list[i:], "break", label, ";") {
			out = append(out, n)
			continue
		}
		start := len(out)
		for _, part := range step {
			space := ""
			if part.space != "" {
				space = " "
			}
			out = append(out, &node{space: space, text: part.text})
		}
		out = append(out, &node{space: " ", text: "continue"}, &node{space: " ", text: loop}, list[i+2])
		out[start].space = n.space
		i += 2
	}
	return out
}

func withoutSpareLabels(list []*node) []*node {
	var out []*node
	for i := 0; i < len(list); i++ {
		n := list[i]
		n.kids = withoutSpareLabels(n.kids)
		if labelled(list[i:]) && i+2 < len(list) && isLoopWord(list[i+2]) {
			body := list[blockIn(list, i+2)]
			body.kids = nearJumps(body.kids, n.text)
			if !names(body.kids, n.text) {
				list[i+2].space = n.space + list[i+1].space
				i++
				continue
			}
		}
		out = append(out, n)
	}
	return out
}

func nearJumps(list []*node, label string) []*node {
	var out []*node
	for i := 0; i < len(list); i++ {
		n := list[i]
		out = append(out, n)
		switch {
		case (n.text == "break" || n.text == "continue") && matches(list[i+1:], label):
			i++
		case isLoopWord(n):
			for i++; i < len(list); i++ {
				out = append(out, list[i])
				if list[i].text == "{" {
					break
				}
			}
		case labelled(list[i:]) && matches(list[i+2:], "{"):
			out = append(out, list[i+1], list[i+2])
			i += 2
		default:
			n.kids = nearJumps(n.kids, label)
		}
	}
	return out
}
