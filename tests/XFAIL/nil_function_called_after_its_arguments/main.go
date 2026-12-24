package main

import "fmt"

type node struct {
	next *node
	f    func(int, int) int
	n    int
}

func (p *node) pointer(n int) int { return p.n + n }
func (p node) value(n int) int    { return p.n + n }

type adder interface{ value(int) int }

func say(s string, n int) int {
	fmt.Println("ran", s)
	return n
}

func try(name string, f func()) {
	defer func() { fmt.Println(name, "->", recover()) }()
	f()
}

func pick(f func(int) int) func(int) int {
	fmt.Println("picked")
	return f
}

func main() {
	var f func(int) int
	var g func(int, int) int
	var p *node
	var a adder
	try("one argument", func() { f(say("a", 1)) })
	try("two arguments", func() { g(say("a", 1), say("b", 2)) })
	try("function from a call", func() { pick(f)(say("a", 1)) })
	try("field of a nil pointer", func() { p.f(say("a", 1), say("b", 2)) })
	try("nil field", func() { (&node{}).f(say("a", 1), say("b", 2)) })
	try("pointer method", func() { p.pointer(say("a", 1)) })
	try("value method", func() { p.value(say("a", 1)) })
	try("nil interface", func() { a.value(say("a", 1)) })
	try("result in an operand", func() { fmt.Println(say("x", 3) + f(say("a", 1))) })
}
