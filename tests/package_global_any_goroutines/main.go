// A package-level any variable is read, asserted, printed, assigned and
// passed on as a local any is (#435), here with a goroutine reading it.
package main

import "fmt"

var v any = "x"

var counter any

func show(x any) { fmt.Println(x) }

func get() any { return v }

func kind() string {
	switch t := v.(type) {
	case string:
		return "string " + t
	case int:
		return fmt.Sprint("int ", t)
	case nil:
		return "nil"
	}
	return "other"
}

func main() {
	show(v)
	s, ok := v.(string)
	fmt.Println(s, ok, v.(string))
	fmt.Println(v, kind(), get(), v == nil, counter == nil)
	fmt.Printf("%v %T\n", v, v)
	local := v
	v = 3
	fmt.Println(local, v, kind())
	counter = v
	v = nil
	fmt.Println(counter, v, kind(), v == nil)
	items := []any{v, counter}
	fmt.Println(items, len(items))
	m := map[string]any{"c": counter}
	fmt.Println(m["c"])

	p := &v
	*p = "through p"
	fmt.Println(v)
	bump := func() { counter = 10 }
	bump()
	fmt.Println(counter)
	v = []int{1, 2}
	v.([]int)[0] = 7
	if xs, ok := v.([]int); ok {
		fmt.Println(xs, len(xs))
	}
	v = point{1, 2}
	fmt.Println(v.(point).y, v)

	// A local any written through a pointer holds the value boxed.
	var local2 any = 1
	q := &local2
	*q = "t"
	fmt.Println(local2)
	*q = nil
	fmt.Println(local2 == nil)

	done := make(chan string)
	go func() { done <- kind() }()
	fmt.Println(<-done)
}

type point struct{ x, y int }
