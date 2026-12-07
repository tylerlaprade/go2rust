// A chain of method calls on a defined integer type whose arguments call
// too: Go makes the calls in lexical order, so each receiver's call runs
// before the calls in the arguments of the method called on its result.
package main

import (
	"fmt"
	"strings"
)

type Tally int

var log []string

func note(s string) { log = append(log, s) }

func (t Tally) Add(n int) Tally {
	note(fmt.Sprintf("add%d", n))
	return t + Tally(n)
}

func (t Tally) Label(s string) string {
	note("label " + s)
	return fmt.Sprintf("%s=%d", s, int(t))
}

func next(n int) int {
	note(fmt.Sprintf("next%d", n))
	return n
}

func name(s string) string {
	note("name " + s)
	return s
}

func main() {
	var t Tally
	r := t.Add(next(1)).Add(next(2)).Add(next(3))
	fmt.Println(r, strings.Join(log, " "))
	log = nil
	s := t.Add(next(4)).Label(name("four"))
	fmt.Println(s, strings.Join(log, " "))
	log = nil
	if t.Add(next(5)).Add(int(t.Add(next(6)))) == 11 {
		fmt.Println(strings.Join(log, " "))
	}
}
