package main

import (
	"fmt"
	"sort"
)

type Group struct {
	Name    string
	Members []string
}

type Pair[K comparable, V any] struct {
	Key K
	Val V
}

func groups(byTeam map[string][]string) []Group {
	names := make([]string, 0, len(byTeam))
	for name := range byTeam {
		names = append(names, name)
	}
	sort.Strings(names)
	out := make([]Group, 0, len(names))
	for _, name := range names {
		out = append(out, Group{Name: name, Members: byTeam[name]})
	}
	return out
}

func pairs[K comparable, V any](m map[K]V, keys []K) []Pair[K, V] {
	out := make([]Pair[K, V], len(keys))
	for i, k := range keys {
		out[i] = Pair[K, V]{k, m[k]}
	}
	return out
}

func main() {
	byTeam := map[string][]string{
		"red":  {"ann", "bob"},
		"blue": {"cy"},
	}
	gs := groups(byTeam)
	fmt.Println(gs)

	// The field shares the entry's elements, not its length.
	g := Group{"red", byTeam["red"]}
	g.Members[0] = "ANN"
	byTeam["red"] = append(byTeam["red"], "dee")
	fmt.Println(g.Members, byTeam["red"])

	missing := Group{Name: "green", Members: byTeam["green"]}
	fmt.Println(missing.Members == nil, len(missing.Members))

	fmt.Println(pairs(byTeam, []string{"blue", "red"}))
	p := Pair[int, []int]{1, map[int][]int{1: {7, 8}}[1]}
	fmt.Println(p.Val)
}
