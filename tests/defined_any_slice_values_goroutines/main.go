package main

import "fmt"

// A defined []any holds boxed elements, as a []any does: its literals,
// appends, element reads and writes, ranges and prints work the same.

type list []any

type bag map[string]any

type item struct{ N int }

func describe(v any) string {
	switch x := v.(type) {
	case int:
		return fmt.Sprint("int ", x)
	case string:
		return "string " + x
	case nil:
		return "nil"
	}
	return fmt.Sprintf("other %v", v)
}

// pair reads x twice in one literal: each read ends before the next.
func pair(x int) list { return list{x, x} }

func main() {
	// A goroutine makes every variable a locked one.
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)

	type local []interface{}
	it := item{4}
	l := list{1, "x", nil, it, 2.5, []int{1}}
	fmt.Println(l, len(l), l[3], l[2] == nil)
	fmt.Printf("%v %d\n", l, len(l[1:]))
	fmt.Println(local{2, "y"}, local{})
	b := bag{"a": 1, "b": "two", "c": nil}
	fmt.Println(b, len(b))
	keyed := list{2: "c", 0: "a"}
	fmt.Println(keyed, keyed[1] == nil)
	var v any = list{it}
	fmt.Println(v)
	l[0] = "changed"
	it.N = 9
	fmt.Println(l[0], l[3], it)
	for i, e := range l {
		if i >= 3 {
			break
		}
		fmt.Println(i, describe(e))
	}
	l = append(l, 99)
	fmt.Println(len(l), l[len(l)-1])
	fmt.Println(l...)
	back, ok := v.(list)
	fmt.Println(back, ok, describe(back[0]))
	fmt.Println(list([]any{"conv", 3})[1], list{true}[0])
	n := 7
	fmt.Println(pair(5), list{n, n, it, it})
}
