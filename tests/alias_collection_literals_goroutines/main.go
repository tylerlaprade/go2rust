package main

import "fmt"

// counts aliases an unnamed map type: its literal is the map, and its
// values share it as a map's do.
type counts = map[string]int

type byName = map[string][]string

// ints and pair alias unnamed slice and array types; their literals are the
// collections, as the map aliases' are (#389).
type ints = []int

type pair = [2]string

func f() ints { return ints{1, 2} }

func g() pair { return pair{"a", "b"} }

func bump(c counts) { c["n"]++ }

func fresh() counts { return counts{"f": 9} }

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	m := counts{"n": 1}
	m["x"] = 2
	fmt.Println(m, len(m))
	s := []counts{m, {"e": 4}}
	s[0]["n"]++
	bump(s[0])
	arr := [1]counts{m}
	arr[0]["x"] = 5
	s = append(s, counts{"k": 2})
	fmt.Println(m, s, arr, len(s))
	var empty = counts{}
	fmt.Println(empty, len(empty), empty == nil, fresh())
	b := byName{"a": {"x", "y"}}
	b["a"] = append(b["a"], "z")
	fmt.Println(b)
	var ptr = &counts{"p": 1}
	(*ptr)["q"] = 2
	fmt.Println(*ptr)
	sl := ints{3}
	sl = append(sl, 4)
	pr := pair{"x", "y"}
	pr[1] = "z"
	mi := map[string]ints{"k": {5}}
	fmt.Println(f(), g(), sl, pr, mi, len(ints{}), len(pair{}))
}
