package main

import "fmt"

// The left's index operands are evaluated before the right-hand side, as
// Go's spec orders an assignment: index() runs before value() (#351).
var j = 0

var trace []string

func index() string {
	trace = append(trace, "index")
	return []string{"x", "y"}[j]
}

func key() string {
	trace = append(trace, "key")
	return "j"
}

// replace gives m a new inner map at "x", which the assignment then writes.
func replace(m map[string]map[string]int) string {
	trace = append(trace, "replace")
	m["x"] = map[string]int{}
	return "x"
}

func value() int {
	trace = append(trace, "value")
	j = 1
	return 5
}

// replaceKey and replaceValue give m a new inner map at "x" from the key
// and from the value, which the assignment then writes, as gc reads the
// inner map after every call.
func replaceKey(m map[string]map[string]int) string {
	trace = append(trace, "replaceKey")
	m["x"] = map[string]int{}
	return "q"
}

func replaceValue(m map[string]map[string]int) int {
	trace = append(trace, "replaceValue")
	m["x"] = map[string]int{}
	return 8
}

var outers = []map[string]map[string]int{{"x": {}}, {"x": {}}}

func outer() map[string]map[string]int {
	trace = append(trace, "outer")
	return outers[j]
}

func okey() string {
	trace = append(trace, "okey")
	j = 1
	return "x"
}

type store struct{ m map[string]int }

var stores = []*store{{m: map[string]int{}}, {m: map[string]int{}}}

func pick() *store { return stores[j] }

func flush(label string) {
	fmt.Println(label, trace)
	trace = nil
	j = 0
}

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	mm := map[string]map[string]int{"x": {}, "y": {}}
	mm[index()]["k"] = value()
	fmt.Println(len(mm["x"]), len(mm["y"]))
	flush("assign")

	mm[index()][key()] = value()
	fmt.Println(mm["x"]["j"], len(mm["y"]))
	flush("assign with key call")

	old := mm["x"]
	mm[replace(mm)]["r"] = value()
	fmt.Println(mm["x"]["r"], old["r"], len(mm["x"]))
	flush("key call replaces the inner map")

	old = mm["x"]
	mm["x"][replaceKey(mm)] = value()
	fmt.Println(mm["x"]["q"], old["q"])
	flush("final key call replaces the inner map")

	old = mm["x"]
	mm[index()]["w"] = replaceValue(mm)
	fmt.Println(mm["x"]["w"], old["w"])
	flush("value call replaces the inner map")

	outer()[okey()]["o"] = value()
	fmt.Println(outers[0]["x"]["o"], outers[1]["x"]["o"])
	flush("outer call before the outer key")

	mm[index()]["n"] += value()
	fmt.Println(mm["x"]["n"], mm["y"]["n"])
	flush("add-assign")

	s := []map[string]int{{}, {}}
	pos := func() int { return j }
	s[pos()]["k"] = value()
	fmt.Println(len(s[0]), len(s[1]))
	flush("slice of maps")

	pick().m["k"] = value()
	fmt.Println(len(stores[0].m), len(stores[1].m))
	flush("field of a call")
}
