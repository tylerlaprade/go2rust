package main

import "fmt"

type Any interface{}

type Display interface {
	Show() string
}

type Debug interface{ Dump() string }

type Formatter interface {
	Display
	Format(n int) string
}

type item struct{ n int }

func (i item) Show() string        { return fmt.Sprint("item ", i.n) }
func (i item) Dump() string        { return fmt.Sprintf("%#v", i) }
func (i item) Format(n int) string { return fmt.Sprint(i.n * n) }

func describe(d Display) string { return d.Show() }

func main() {
	var a Any = 7
	fmt.Println(a)
	var d Display = item{2}
	fmt.Println(describe(d), d)
	var g Debug = item{3}
	fmt.Println(g.Dump())
	var f Formatter = item{4}
	fmt.Println(f.Format(3), f.Show())
	if s, ok := a.(int); ok {
		fmt.Println(s + 1)
	}
	items := []Display{item{5}, d}
	for _, it := range items {
		fmt.Println(it.Show())
	}
	m := map[string]Any{"x": 1, "y": "two"}
	fmt.Println(m)
}
