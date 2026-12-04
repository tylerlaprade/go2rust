// %+v prints the field names of a struct wherever it sits: in a slice, a
// map, an array, a slice of slices, or a field of one of those. A %v that a
// String method prints while a %+v is printing prints none.
package main

import "fmt"

type P struct{ X, Y int }

type Board struct {
	Items []P
	Cells [1][1]P
	ByKey map[string]P
	Rows  [][]P
}

type Named struct{ In P }

func (n Named) String() string { return fmt.Sprintf("named %v %v", n.In, []P{n.In}) }

type Wrapper struct {
	Name  string
	Board Board
	Tags  []string
}

func main() {
	b := Board{Items: []P{{1, 2}}, ByKey: map[string]P{"k": {3, 4}}, Rows: [][]P{{{5, 6}}, nil}}
	fmt.Printf("%+v\n", b)
	fmt.Printf("%+v\n", [][]P{{{5, 6}}})
	fmt.Printf("%+v\n", map[string]P{"m": {7, 8}})
	fmt.Printf("%+v\n", b.Items)
	fmt.Printf("%v %+v\n", b, []Named{{P{9, 9}}})
	fmt.Println(b, fmt.Sprintf("%+v", b.Items[0]))
	w := Wrapper{Name: "w", Board: b, Tags: []string{"t"}}
	fmt.Printf("%+v\n%v\n", w, w)
	fmt.Printf("%+v|%v\n", [2]P{{1, 1}}, map[P]string{{2, 2}: "two"})

	// The same printed from a goroutine, so every value is behind a lock.
	done := make(chan string)
	go func() { done <- fmt.Sprintf("%+v %v", w, b.ByKey) }()
	fmt.Println(<-done)
}
