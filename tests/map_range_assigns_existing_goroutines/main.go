package main

import "fmt"

// for k, v = range m assigns existing variables Go's copy of each entry's
// key and value (#367). A goroutine ranges the same way.
type P struct{ X int }

type Items []int

type holder struct {
	key   string
	value float64
}

func main() {
	m := map[string]int{"a": 7}
	var k string
	var v int
	for k, v = range m {
	}
	fmt.Println(k, v)

	structs := map[string]P{"p": {1}}
	var p P
	for k, p = range structs {
		p.X = 99
	}
	fmt.Println(k, p.X, structs["p"].X)

	words := map[int]string{1: "one", 2: "two"}
	var n int
	var w string
	sum, letters := 0, 0
	for n, w = range words {
		sum += n
		letters += len(w)
	}
	// n and w hold the last entry visited, whichever it was.
	fmt.Println(sum, letters, words[n] == w)

	var h holder
	floats := map[string]float64{"pi": 3.5}
	for h.key, h.value = range floats {
	}
	fmt.Println(h.key, h.value)

	flags := map[bool]bool{false: true}
	var b bool
	for _, b = range flags {
	}
	fmt.Println(b)

	nested := map[string][]int{"s": {1, 2}}
	var sl []int
	for k, sl = range nested {
	}
	sl[0] = 5
	fmt.Println(k, nested["s"][0], len(sl))

	// A nil slice entry makes sl nil, and so does a nil slice field.
	nils := map[string][]int{"n": nil}
	for k, sl = range nils {
	}
	fmt.Println(k, sl == nil, len(sl))
	var field struct{ xs []int }
	sl = []int{1}
	sl = field.xs
	fmt.Println(sl == nil)

	// A defined slice type's values range into a []int and into a
	// variable of the type, a nil one too.
	itemsMap := map[string]Items{"i": {4, 5}}
	for k, sl = range itemsMap {
	}
	var it Items
	for k, it = range itemsMap {
	}
	fmt.Println(k, sl, it, len(it))
	nilItems := map[string]Items{"z": nil}
	for k, it = range nilItems {
	}
	fmt.Println(k, it == nil)

	inner := map[string]map[string]int{"m": {"x": 1}}
	var im map[string]int
	for k, im = range inner {
	}
	im["y"] = 2
	fmt.Println(k, len(inner["m"]))

	ptrs := map[string]*P{"q": {3}}
	var pp *P
	for k, pp = range ptrs {
	}
	pp.X = 4
	fmt.Println(k, ptrs["q"].X)

	anys := map[string]any{"z": 2.5}
	var a any
	for k, a = range anys {
	}
	fmt.Println(k, a)

	var count int
	for k = range m {
		count++
	}
	fmt.Println(k, count)

	done := make(chan string)
	go func() {
		var gk string
		var gv P
		for gk, gv = range structs {
			gv.X++
		}
		done <- fmt.Sprint(gk, gv.X, structs["p"].X)
	}()
	fmt.Println(<-done)
}
