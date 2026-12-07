// A defined slice of maps, type Table []map[string]int, as a struct field,
// a generic struct's type argument and a value read through a pointer:
// each prints as fmt prints a slice of maps.
package main

import "fmt"

type Table []map[string]int

type Flags []map[string]bool

type Report struct {
	Name string
	Rows Table
}

type Rows[S ~[]map[string]int] struct{ S S }

func (r Rows[S]) Last() map[string]int { return r.S[len(r.S)-1] }

type Box[T any] struct{ V T }

func main() {
	r := Report{"q1", Table{{"a": 10}, {"b": 2, "a": 1}}}
	fmt.Println(r, r.Rows, len(r.Rows))
	fmt.Printf("%+v %v\n", r, r.Rows)
	p := &r
	p.Rows = append(p.Rows, map[string]int{"c": 3})
	fmt.Println(p.Rows, p.Rows[2]["c"])
	g := Rows[Table]{S: r.Rows}
	fmt.Println(g, g.S, g.Last())
	b := Box[Flags]{V: Flags{{"on": true}, {}}}
	fmt.Println(b, b.V)
	var empty Report
	fmt.Println(empty, empty.Rows == nil)
}
