package main

import (
	"fmt"
	"strings"
)

type Celsius float64

func (c Celsius) String() string { return fmt.Sprintf("%.1f°C", float64(c)) }

type Counter struct{ n int }

func (c *Counter) Inc()        { c.n++ }
func (c Counter) Value() int   { return c.n }
func (c Counter) Label() string { return "counter" }

type Valuer interface{ Value() int }
type Incer interface {
	Inc()
	Value() int
}

type Box struct{ *Counter }

func pair() Box { return Box{&Counter{n: 41}} }

func main() {
	// Value methods of an embedded named type, through an interface.
	var s fmt.Stringer = struct{ Celsius }{21.5}
	fmt.Println(s.String(), s)

	// An embedded pointer: its pointer methods are the struct's.
	c := &Counter{}
	var i Incer = struct{ *Counter }{c}
	i.Inc()
	i.Inc()
	fmt.Println(i.Value(), c.n)

	// A value method promoted through an embedded pointer, called on a
	// value that is not addressable.
	fmt.Println(pair().Value(), pair().Label())

	// The method set of a pointer to an unnamed struct.
	p := &struct {
		Counter
		tag string
	}{Counter{5}, "t"}
	var j Incer = p
	j.Inc()
	fmt.Println(j.Value(), p.tag)

	// Two unnamed structs with the same field names and different
	// embedded types are different types.
	var a any = struct{ Counter }{Counter{1}}
	var b any = struct{ *Counter }{&Counter{1}}
	_, aIs := a.(Valuer)
	_, bIs := b.(Incer)
	_, aInc := a.(Incer)
	fmt.Println(aIs, bIs, aInc, strings.Contains(fmt.Sprintf("%T", b), "*main.Counter"))
}
