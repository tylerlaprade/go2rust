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

// Inner is a defined map type an outer map holds.
type Inner map[string]int

func replaceInner(m map[string]Inner) int {
	trace = append(trace, "replaceInner")
	m["x"] = Inner{}
	return 9
}

// at is a key variable that moveAt changes from the final key.
var at = "x"

func moveAt() string {
	trace = append(trace, "moveAt")
	at = "y"
	return "k"
}

// global is a package-level outer map that replaceGlobal changes.
var global = map[string]map[string]int{"x": {}}

func replaceGlobal() int {
	trace = append(trace, "replaceGlobal")
	global["x"] = map[string]int{}
	return 7
}

func replaceMiddle(m map[string]map[string]map[string]int) int {
	trace = append(trace, "replaceMiddle")
	m["x"] = map[string]map[string]int{"y": {}}
	return 8
}

func consume(ch chan string) int {
	trace = append(trace, "consume:"+<-ch)
	return 9
}

type store struct{ m map[string]int }

var stores = []*store{{m: map[string]int{}}, {m: map[string]int{}}}

func pick() *store { return stores[j] }

// replaceRow gives s a new map at 0, and replaceField gives stores[0] a
// new map, which the assignment then writes.
func replaceRow(s []map[string]int) int {
	trace = append(trace, "replaceRow")
	s[0] = map[string]int{}
	return 7
}

func replaceField() int {
	trace = append(trace, "replaceField")
	stores[0].m = map[string]int{}
	return 8
}

// Key is the type of a conversion in an outer key, which reads k after
// valueChangesKey has changed it.
type Key string

var k Key = "x"

func valueChangesKey() int {
	trace = append(trace, "valueChangesKey")
	k = "y"
	return 4
}

func replaceOuter(s []map[string]map[string]int) int {
	trace = append(trace, "replaceOuter")
	s[0] = map[string]map[string]int{"x": {}}
	return 5
}

// replaceElem changes the element an outer key reads.
func replaceElem(s []string) int {
	trace = append(trace, "replaceElem")
	s[0] = "y"
	return 7
}

// prefix and neg are read after the value changes them, in a binary or
// a unary outer key whose call runs before the value.
var prefix = "x"

var neg = 1

func blank() string {
	trace = append(trace, "blank")
	return ""
}

func zero() int {
	trace = append(trace, "zero")
	return 0
}

func changePrefix() int {
	trace = append(trace, "changePrefix")
	prefix = "y"
	neg = 2
	return 8
}

// flag && enabled is evaluated where it is, before flip() changes flag.
var flag = false

var enabled = true

func flip() string {
	trace = append(trace, "flip")
	flag = true
	return "k"
}

// A pointer to a map is read where it is used, after a value that
// replaces the map through it; a type assertion to a string is copied out
// where it is, before flipBox changes what the box holds.
func replaceThrough(p *map[string]int) int {
	trace = append(trace, "replaceThrough")
	*p = map[string]int{}
	return 6
}

type box struct{ v any }

var boxed = &box{v: "x"}

func flipBox() string {
	trace = append(trace, "flipBox")
	boxed.v = "y"
	return "k"
}

// A compound assignment, and ++, run the operand's call before the map is
// read and written, so replaceCounts's new map gets the update.
func replaceCounts(m map[string]map[string]int) string {
	trace = append(trace, "replaceCounts")
	m["x"] = map[string]int{}
	return "x"
}

func addend() int {
	trace = append(trace, "addend")
	return 5
}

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

	defined := map[string]Inner{"x": {}}
	oldInner := defined["x"]
	defined[index()]["d"] = replaceInner(defined)
	fmt.Println(defined["x"]["d"], oldInner["d"])
	flush("value call replaces a defined inner map")

	moved := map[string]map[string]int{"x": {}, "y": {}}
	moved[at][moveAt()] = 7
	fmt.Println(moved["x"]["k"], moved["y"]["k"])
	flush("outer key read after the final key call")

	oldGlobal := global["x"]
	global[index()]["g"] = replaceGlobal()
	fmt.Println(global["x"]["g"], oldGlobal["g"])
	flush("value call replaces a package-level map's inner map")

	three := map[string]map[string]map[string]int{"x": {"y": {}}}
	oldMiddle := three["x"]["y"]
	three[index()]["y"]["k"] = replaceMiddle(three)
	fmt.Println(three["x"]["y"]["k"], oldMiddle["k"])
	flush("value call replaces a middle map")

	keys := make(chan string, 2)
	keys <- "a"
	keys <- "b"
	received := map[string]map[string]int{"x": {}}
	received[index()][<-keys] = consume(keys)
	fmt.Println(received["x"])
	flush("received key before the value's receive")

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

	oldRow := s[0]
	s[pos()]["r"] = replaceRow(s)
	fmt.Println(s[0]["r"], oldRow["r"])
	flush("value call replaces the slice's map")

	oldField := stores[0].m
	pick().m["r"] = replaceField()
	fmt.Println(stores[0].m["r"], oldField["r"])
	flush("value call replaces the field's map")

	byKey := map[string]map[string]int{"x": {}, "y": {}}
	byKey[string(k)]["v"] = valueChangesKey()
	fmt.Println(byKey["x"]["v"], byKey["y"]["v"])
	flush("converted outer key read after the value")

	chain := []map[string]map[string]int{{"x": {}}}
	oldOuter := chain[0]
	chain[pos()]["x"]["k"] = replaceOuter(chain)
	fmt.Println(chain[0]["x"]["k"], oldOuter["x"]["k"])
	flush("value call replaces a chain's slice base")

	elems := []string{"x"}
	byKeys := map[string]map[string]int{"x": {}, "y": {}}
	byKeys[elems[pos()]]["k"] = replaceElem(elems)
	fmt.Println(byKeys["x"]["k"], byKeys["y"]["k"])
	flush("outer key's element read after the value")

	byPrefix := map[string]map[string]int{"x": {}, "y": {}}
	byPrefix[prefix+blank()]["k"] = changePrefix()
	fmt.Println(byPrefix["x"]["k"], byPrefix["y"]["k"])
	flush("binary outer key read after the value")

	prefix = "x"
	byNeg := map[int]map[string]int{-1: {}, -2: {}}
	byNeg[-(neg + zero())]["k"] = changePrefix()
	fmt.Println(byNeg[-1]["k"], byNeg[-2]["k"])
	flush("unary outer key read after the value")

	byFlag := map[bool]map[string]int{false: {}, true: {}}
	byFlag[flag && enabled][flip()] = 9
	fmt.Println(byFlag[false]["k"], byFlag[true]["k"])
	flush("short-circuit outer key before a later call")

	through := map[string]int{}
	oldThrough := through
	pt := &through
	(*pt)["k"] = replaceThrough(pt)
	fmt.Println(through["k"], oldThrough["k"])
	flush("map read through a pointer after the value")

	byBox := map[string]map[string]int{"x": {}, "y": {}}
	byBox[boxed.v.(string)][flipBox()] = 1
	fmt.Println(byBox["x"]["k"], byBox["y"]["k"])
	flush("asserted outer key before a later call")

	counts := map[string]map[string]int{"x": {}}
	oldCounts := counts["x"]
	counts[replaceCounts(counts)]["r"] += addend()
	counts[okey()]["r"]++
	counts[okey()]["s"] -= 2
	fmt.Println(counts["x"]["r"], counts["x"]["s"], oldCounts["r"])
	flush("compound assignment after the operand's call")
}
