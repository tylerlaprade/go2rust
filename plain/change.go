package plain

import (
	"slices"
	"strings"
)

func madeList(list []*node) ([]*node, int) {
	end := slices.IndexFunc(list, func(n *node) bool { return n.text == ">" })
	switch {
	case matches(list[end:], ">", "::", "make", "("):
		return code("Vec::new()"), end + 4
	case matches(list[end:], ">", "::", "make_len", "("):
		return code("vec![$; $]", zeroOf(list[5:end]), position(list[end+3].kids)), end + 4
	}
	return nil, 0
}

func grown(owner *node, added []*node) []*node {
	if len(split(added)) == 1 {
		return code("$.push($)", []*node{owner}, split(added)[0])
	}
	return code("$.extend([$])", []*node{owner}, added)
}

func put(place *node) []*node {
	sets := slices.IndexFunc(place.kids, func(n *node) bool { return strings.HasSuffix(n.text, "=") })
	at, value := place.kids[:sets], place.kids[sets+1:]
	if place.fromMap {
		last := len(at) - 1
		return code("$.insert($, $)", at[:last], at[last].kids, value)
	}
	for _, n := range at[1:] {
		if n.text == "[" && !n.kids[len(n.kids)-1].index {
			n.kids = position(n.kids)
		}
	}
	return place.kids
}

func updated(owner []*node, call *node) []*node {
	comma := slices.IndexFunc(call.kids, func(n *node) bool { return n.text == "," })
	at, change := call.kids[:comma], call.kids[comma+1:]
	take := "copied"
	if call.copied {
		take = "cloned"
	}
	was := code("$.get($)."+take+"().unwrap_or_default()", copies(owner), key(copies(at)))
	return code("$.insert($, $)", owner, at, replaced(change[3:], change[1].text, was))
}

func copies(list []*node) []*node {
	made := make([]*node, len(list))
	for i, n := range list {
		same := *n
		same.kids = copies(n.kids)
		made[i] = &same
	}
	return made
}

func replaced(list []*node, name string, with []*node) []*node {
	var out []*node
	for _, n := range list {
		if n.text == name {
			made := copies(with)
			made[0].space = n.space
			out = append(out, made...)
			continue
		}
		n.kids = replaced(n.kids, name, with)
		out = append(out, n)
	}
	return out
}
