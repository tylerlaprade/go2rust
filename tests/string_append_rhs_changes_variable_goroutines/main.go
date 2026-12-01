package main

import "fmt"

type tag string

type text struct{ s string }

// next changes t.s, which t.s += t.next() appends to.
func (t *text) next() string {
	t.s = "b"
	return "c"
}

var global = "g"

func bump() string {
	global = "h"
	return "i"
}

// s += f(), where f reads or assigns s: Go appends f's result to the value
// s holds once f returns (#512).
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	str := "x"
	grow := func() string { str = "y"; return "z" }
	str += grow()
	fmt.Println(str)

	str += str
	fmt.Println(str)

	read := func() string { return str + "!" }
	str += read()
	fmt.Println(str)

	t := &text{s: "a"}
	t.s += t.next()
	fmt.Println(t.s)

	ss := []string{"p", "q"}
	at := func() int { return 1 }
	set := func() string { ss[1] = "r"; return "s" }
	ss[at()] += set()
	fmt.Println(ss)

	global += bump()
	fmt.Println(global)

	p := &str
	*p += grow()
	fmt.Println(str, *p)

	n := tag("m")
	more := func() tag { n = "n"; return "o" }
	n += more()
	fmt.Println(n)
}
