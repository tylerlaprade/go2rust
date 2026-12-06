// The value of a range over a map of slices is a slice variable of its
// own: a copy of the entry's header, nil for a nil entry, that a struct
// field, an argument, a declaration, a map literal and an assignment take
// as any slice variable, and that reassigning leaves the map alone.
package main

import (
	"fmt"
	"sort"
)

type Group struct {
	Name    string
	Members []string
}

func count(s []string) int { return len(s) }

func grow(s []string) []string {
	s = append(s, "extra")
	return s
}

func main() {
	teams := map[string][]string{"red": {"ann", "bob"}, "blue": nil}
	var groups []Group
	total := 0
	var lines []string
	for name, members := range teams {
		groups = append(groups, Group{name, members})
		total += count(members)
		copied := members
		index := map[string][]string{name: members}
		lines = append(lines, fmt.Sprint(name, copied == nil, len(index[name]), Group{Members: members}.Members == nil))
	}
	sort.Strings(lines)
	sort.Slice(groups, func(i, j int) bool { return groups[i].Name < groups[j].Name })
	fmt.Println(lines, groups, total)

	for name, members := range teams {
		members = append(members, "zed")
		if name == "blue" {
			members = nil
		}
		_ = grow(members)
	}
	fmt.Println(teams["red"], teams["blue"] == nil, len(teams))

	for _, members := range teams {
		if len(members) > 0 {
			members[0] = "ANN"
		}
	}
	fmt.Println(teams["red"])

	var funcs []func() int
	for _, members := range teams {
		funcs = append(funcs, func() int { return len(members) })
	}
	sum := 0
	for _, f := range funcs {
		sum += f()
	}
	fmt.Println(sum)
}
