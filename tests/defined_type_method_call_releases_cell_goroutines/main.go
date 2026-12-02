package main

import "fmt"

// A method called on a variable of a defined type that is not a struct, a
// number, a slice or a map, holds no lock on the variable while it runs, as
// a struct's method doesn't: the other operand of a comparison can call a
// method value of the same variable, which reads or writes it. The same
// program with a goroutine, so every value is behind a lock.

type Foo int64

func (f *Foo) F() int64 { return int64(*f) }
func (f *Foo) Inc() int64 {
	*f++
	return int64(*f)
}

type Bar int64

func (b Bar) F() int64 { return int64(b) }

type Names []string

func (n *Names) Add(s string) int {
	*n = append(*n, s)
	return len(*n)
}
func (n Names) Count() int { return len(n) }

type Counts map[string]int

func (c Counts) Bump(k string) int {
	c[k]++
	return c[k]
}

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	foo := Foo(123)
	f := foo.F
	inc := foo.Inc
	fmt.Println(foo.F() == f(), foo.F() < inc(), foo)

	bar := Bar(7)
	g := bar.F
	fmt.Println(bar.F() == g())

	var names Names
	add := names.Add
	fmt.Println(names.Add("a")+add("b"), names.Count(), names)

	counts := Counts{}
	bump := counts.Bump
	fmt.Println(counts.Bump("x")+bump("x"), counts["x"])
}
