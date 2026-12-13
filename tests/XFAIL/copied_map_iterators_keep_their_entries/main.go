package main

import (
	"fmt"
	"reflect"
	"sort"
)

type point struct{ X, Y int }

func main() {
	m := map[int]string{1: "one", 2: "two", 3: "three"}
	it := reflect.ValueOf(m).MapRange()
	it.Next()
	first := it.Key().Int()
	c := *it
	c.Next()
	fmt.Println("copy moved on:", c.Key().Int() != first, "original kept its entry:", it.Key().Int() == first)
	k, v := it.Key(), it.Value()
	it.Next()
	fmt.Println("earlier key and value kept:", k.Int() == first, v.String() == m[int(first)])

	var keys []int
	var vals []string
	for it := reflect.ValueOf(m).MapRange(); it.Next(); {
		keys = append(keys, int(it.Key().Int()))
		vals = append(vals, it.Value().String())
	}
	sort.Ints(keys)
	sort.Strings(vals)
	fmt.Println(keys, vals)

	pm := map[point][]int{{1, 2}: {3}, {4, 5}: nil, {0, 0}: {1, 2, 3}}
	fmt.Println(pm)
	mk := reflect.ValueOf(pm).MapKeys()
	sort.Slice(mk, func(i, j int) bool { return mk[i].Field(0).Int() < mk[j].Field(0).Int() })
	for _, k := range mk {
		fmt.Print(k.Interface(), "=", reflect.ValueOf(pm).MapIndex(k).Len(), " ")
	}
	fmt.Println()
	nested := map[string]map[string]int{"a": {"x": 1}, "b": {"y": 2, "z": 3}}
	fmt.Printf("%v %d\n", nested, len(nested["b"]))
}
