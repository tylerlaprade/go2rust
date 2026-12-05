// A struct field of a type defined over string takes a value of that type
// read from anywhere: an element of a slice, a map entry, a call, a
// constant, a range value or a conversion, in a plain or a generic struct.
// The goroutine makes the program use thread-safe cells.
package main

import (
	"fmt"
	"strings"
)

type Color string

func (c Color) Upper() Color { return Color(strings.ToUpper(string(c))) }

const Gold Color = "gold"

type Swatch struct {
	Name  string
	Color Color
}

type Box[A any] struct{ V A }

func pick(cs []Color, i int) Color { return cs[i] }

func First[A any](xs []A) Box[A] { return Box[A]{xs[0]} }

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	cs := []Color{"red", "blue"}
	byName := map[string]Color{"sky": "azure"}
	a := Swatch{"a", cs[1]}
	b := Swatch{Name: "b", Color: byName["sky"]}
	c := Swatch{"c", pick(cs, 0)}
	d := Swatch{Color: Gold, Name: "d"}
	e := Swatch{"e", Color("plain").Upper()}
	var all []Swatch
	for i, col := range cs {
		all = append(all, Swatch{fmt.Sprint(i), col})
	}
	cs[0] = "changed"
	fmt.Println(a, b, c, d, e, all)
	fmt.Println(First(cs), First([]Color{Gold}), Box[Color]{cs[1]})
	fmt.Printf("%v %q %s\n", a.Color, b.Color, all[0].Color)
}
