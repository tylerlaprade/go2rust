// A function of another package, or a method value, taken as a func value
// initializes a variable of a func type or a defined func type, and is
// assigned to a package variable, a local a closure captured, a field and
// the variable a pointer points at, as a function of this package is.
package main

import (
	"fmt"
	"strings"
)

type Handler func(string) string

type S struct{ f func(string) string }

type T struct{ n int }

func (t T) Tag(s string) string { return fmt.Sprint(s, "#", t.n) }

var defaultH Handler = strings.ToLower
var table = map[string]Handler{"up": strings.ToUpper}

func shout(s string) string { return s + "!" }

func main() {
	var h Handler = strings.ToLower
	var h2 Handler = shout
	var h3 func(string) string = strings.ToUpper
	var h4 Handler = T{3}.Tag
	h5 := Handler(strings.TrimSpace)
	fmt.Println(h("A"), h2("b"), h3("c"), h4("d"), h5(" e "))

	table["low"] = strings.ToLower
	table["def"] = defaultH
	fmt.Println(defaultH("A"), table["up"]("b"), table["low"]("C"), table["def"]("D"))
	defaultH = strings.ToUpper
	fmt.Println(defaultH("e"), table["def"]("F"))
	defaultH = T{9}.Tag
	fmt.Println(defaultH("g"))

	f := strings.ToLower
	g := func() string { return f("Ab") }
	f = strings.ToUpper
	fmt.Println(g())
	f = shout
	fmt.Println(g())
	p := &f
	*p = strings.TrimSpace
	fmt.Println(g() == "Ab", f(" z "))
	*p = T{1}.Tag
	fmt.Println(g())

	s := S{f: strings.ToLower}
	k := func() string { return s.f("Q") }
	s.f = strings.ToUpper
	fmt.Println(k())
	s.f = shout
	fmt.Println(k())
}
