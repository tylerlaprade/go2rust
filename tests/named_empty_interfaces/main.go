package main

import "fmt"

type Empty interface{}

type Thing = interface{}

type Wider interface{ Empty }

type Holder struct {
	v Empty
}

func show(e Empty) string { return fmt.Sprint(e) }

func pick(ok bool) Empty {
	if ok {
		return "yes"
	}
	return nil
}

func main() {
	var a Empty = 7
	fmt.Println(a, show(a), show(2.5))
	list := []Empty{1, "two", 3.0}
	fmt.Println(list, len(list))
	m := map[string]Empty{"k": true}
	fmt.Println(m["k"], m)
	h := Holder{v: list[1]}
	fmt.Println(h.v, pick(true), pick(false) == nil)
	if n, ok := a.(int); ok {
		fmt.Println(n * 2)
	}
	switch v := list[2].(type) {
	case float64:
		fmt.Println("float", v)
	}
	var b Empty
	fmt.Println(b == nil, b)
	var t Thing = a
	var w Wider = t
	type Local interface{}
	var l Local = w
	fmt.Println(t, w, l)
	things := []Thing{l, h}
	fmt.Println(len(things), things[0])
}
