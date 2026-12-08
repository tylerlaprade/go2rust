package main

import "fmt"

type Handler func(string) string

func describe(h Handler, m map[string]int, s []int, p *int, e error) string {
	out := ""
	switch h {
	case nil:
		out += "no handler;"
	default:
		out += "handler " + h("x") + ";"
	}
	switch m {
	case nil:
		out += "nil map;"
	default:
		out += fmt.Sprint("map ", len(m), ";")
	}
	switch s {
	case nil:
		out += "nil slice;"
	}
	switch p {
	case nil:
		out += "nil ptr;"
	default:
		out += fmt.Sprint("ptr ", *p, ";")
	}
	switch e {
	case nil:
		out += "ok"
	default:
		out += "err " + e.Error()
	}
	return out
}

func lookup(k string) []string {
	if k == "" {
		return nil
	}
	return []string{k}
}

func main() {
	for _, k := range []string{"", "a"} {
		switch v := lookup(k); v {
		case nil:
			fmt.Println("missing")
			fallthrough
		default:
			fmt.Println("checked", len(v))
		}
	}
	switch m := make(map[int]int); m {
	case nil:
		fmt.Println("nil map")
	default:
		fmt.Println("made map")
	}
	n := 3
	fmt.Println(describe(nil, nil, nil, nil, nil))
	fmt.Println(describe(func(s string) string { return s + s }, map[string]int{"a": 1}, []int{}, &n, fmt.Errorf("bad")))
}
