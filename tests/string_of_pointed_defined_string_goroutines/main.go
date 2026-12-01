package main

import (
	"fmt"
	"strings"
)

type code string

// Text is written for a nil receiver too.
func (c *code) Text() string {
	if c == nil {
		return "none"
	}
	return string(*c)
}

func upper(p *code) string { return strings.ToUpper(string(*p)) }

type item struct{ name code }

var current *code

// string(*p) of a pointer to a defined string type reads the string the
// pointer's variable holds (#552).
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	c := code("x")
	p := &c
	fmt.Println(string(*p), string(*p)+"!", string(*p) == "x", len(string(*p)))
	fmt.Println(c.Text(), p.Text(), upper(p))
	var none *code
	fmt.Println(none.Text())

	it := item{name: "field"}
	q := &it.name
	fmt.Println(string(*q), []byte(string(*q))[0])

	g := code("global")
	current = &g
	fmt.Println(string(*current))

	*p = "y"
	fmt.Println(string(*p), c)
}
