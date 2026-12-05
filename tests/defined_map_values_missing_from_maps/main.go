package main

import (
	"fmt"
	"sort"
	"strings"
)

// m[k] of a missing key is the zero value of the map's value type. For a
// defined map type that is a nil map, which len, range and the type's own
// methods take, as they take a nil map of the underlying type.

type Set map[string]bool

func (s Set) String() string {
	keys := make([]string, 0, len(s))
	for k := range s {
		keys = append(keys, k)
	}
	sort.Strings(keys)
	return "{" + strings.Join(keys, ",") + "}"
}

func (s Set) Has(k string) bool { return s[k] }

func main() {
	groups := map[int]Set{1: {"x": true, "a": true}}
	fmt.Println(groups[1], groups[2])
	none := groups[2]
	one := groups[1]
	fmt.Println(len(groups[2]), none.Has("x"), one.Has("x"), groups[2] == nil)
	for k := range groups[3] {
		fmt.Println("never", k)
	}
	missing := groups[4]
	fmt.Printf("%v %d\n", missing, len(missing))
}
