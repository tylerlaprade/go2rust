// A pointer to a number, a string or a bool held in a struct field, or in
// an element of a slice, an array or a map, prints as fmt prints it: <nil>
// when it is nil, and an address otherwise. Printing one used to read its
// pointee, which didn't build for an element and panicked for a nil field.
package main

import "fmt"

type W struct {
	P   *int
	Arr [2]*int
	Sl  []*float64
	M   map[string]*bool
}

func main() {
	ps := []*int{nil}
	arr := [2]*string{}
	w := W{Sl: []*float64{nil}, M: map[string]*bool{"k": nil}}
	fmt.Println(ps[0], arr[1], w.P, w.Arr[0], w.Sl[0], w.M["k"], w.M["missing"])
	fmt.Printf("%v %v %v %v|\n", ps[0], w.P, w.Arr[0], w.M["k"])
	s := fmt.Sprint(ps[0], w.Arr[1])
	fmt.Println(s, ps, len(w.Sl))

	x := 5
	w.P = &x
	ps[0] = &x
	for _, text := range []string{fmt.Sprint(w.P), fmt.Sprint(ps[0]), fmt.Sprintf("%v", w.P)} {
		fmt.Print(len(text) > 2 && text[:2] == "0x", " ")
	}
	fmt.Println(*w.P, *ps[0])

	// A worker prints the fields while the main goroutine waits.
	done := make(chan string)
	var q W
	go func() { done <- fmt.Sprint(q.P, q.Arr[0], len(q.Sl)) }()
	fmt.Println(<-done)
}
