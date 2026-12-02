package main

import "fmt"

// &x assigned to an interface{} variable, local or package-level, holds the
// pointer: the variable sees later writes to x, and asserts to *T.

var sink interface{}

type N struct{ a int }

func main() {
	var n N
	var local interface{}
	local = &n
	sink = &n
	n.a = 5
	fmt.Println(local.(*N).a, sink.(*N).a)

	count := 1
	local = &count
	count = 2
	fmt.Println(*local.(*int))

	var s struct{ b string }
	sink = &s
	s.b = "anon"
	fmt.Println(sink.(*struct{ b string }).b)
}
