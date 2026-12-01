package main

import "fmt"

type Empty interface{}

type Alias = Empty

type Display interface {
	Show() string
	Extra()
}

type Viewer interface{ Show() string }

type item struct{ n int }

func (i item) Show() string { return fmt.Sprint("item ", i.n) }
func (i item) Extra()       {}

func view(v Viewer) string { return v.Show() }

func reset(d Display) Display {
	d = nil
	return d
}

func keep(d Display, other Display) Display {
	if d == nil {
		d = other
	}
	return d
}

func takeAlias(a Alias) Alias { return a }

// Wrapped has Inner's methods by embedding it and none of its own.
type Inner interface {
	Less(other Inner) bool
}

type Wrapped interface{ Inner }

type num int

func (n num) Less(other Inner) bool { return n < other.(num) }

func main() {
	var a Alias = 3
	b := takeAlias(a)
	fmt.Println(a, b)
	var d Display = item{1}
	fmt.Println(view(d), reset(d) == nil, keep(nil, d).Show())
	ds := []Display{d, item{2}}
	m := map[Display]int{d: 1}
	fmt.Println(len(ds), m[item{1}])
	var w Wrapped = num(9)
	var i Inner = num(10)
	fmt.Println(w.Less(num(10)), i.Less(num(3)))
}
