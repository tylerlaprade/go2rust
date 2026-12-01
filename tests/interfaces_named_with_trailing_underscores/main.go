package main

import "fmt"

type Debug_ interface{ A() string }

type Debug__ interface {
	Debug_
	B() string
}

type Display interface{ Show() string }

type Display_ interface{ Show2() string }

type v struct{}

func (v) A() string     { return "a" }
func (v) B() string     { return "b" }
func (v) Show() string  { return "show" }
func (v) Show2() string { return "show2" }

func main() {
	var d Debug__ = v{}
	var e Debug_ = d
	fmt.Println(d.A(), d.B(), e.A())
	var s Display = v{}
	var s2 Display_ = v{}
	fmt.Println(s.Show(), s2.Show2())
}
