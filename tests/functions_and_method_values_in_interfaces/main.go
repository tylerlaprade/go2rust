// Named functions and method values stored in interface values, any or
// []any, are the func values a type switch or an assertion on their func
// type finds, as func variables and literals already were.
package main

import (
	"fmt"
	"strings"
)

type Greeter struct{ name string }

func (g Greeter) Greet(s string) string { return g.name + " greets " + s }

func (g *Greeter) Rename(s string) string { g.name = s; return s }

func shout(s string) string { return strings.ToUpper(s) }

func self(n int) interface{} { return self }

func call(h any, arg string) string {
	switch fn := h.(type) {
	case func(string) string:
		return fn(arg)
	case func():
		fn()
		return "called"
	case func(int) interface{}:
		return fmt.Sprint("self-returning ", fn(1) != nil)
	default:
		return fmt.Sprintf("not a func: %T", h)
	}
}

func main() {
	var v func(string) string = shout
	lit := func(s string) string { return s + "!" }
	g := &Greeter{"bo"}
	hs := []any{shout, v, lit, g.Greet, g.Rename, func() {}, self, 42}
	for _, h := range hs {
		fmt.Println(call(h, "hi"))
	}
	fmt.Println(g.name)
	var direct any = shout
	f, ok := direct.(func(string) string)
	_, notInt := direct.(func(int) int)
	fmt.Println(ok, f("x"), notInt)
	copied := hs[0]
	fmt.Println(call(copied, "copy"))
}
