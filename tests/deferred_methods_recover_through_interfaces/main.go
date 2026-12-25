package main

import "fmt"

type catcher interface{ stop(name string) }
type value struct{ id int }
type outer struct{ value }
type pointed struct{ *value }
type deep struct{ outer }
type held struct{ catcher }

func (v value) stop(name string) { fmt.Println(name, recover()) }

type direct struct{ id int }

func (d *direct) stop(name string) { fmt.Println(name, recover()) }

type outerDirect struct{ direct }

func try(name string, f func()) {
	defer func() {
		if r := recover(); r != nil {
			fmt.Println(name, "NOT RECOVERED", r)
		}
	}()
	f()
}

func main() {
	try("interface", func() { var c catcher = value{1}; defer c.stop("interface"); panic(1) })
	try("interface of pointer", func() { var c catcher = &value{1}; defer c.stop("interface of pointer"); panic(1) })
	try("interface of embedded", func() { var c catcher = outer{value{1}}; defer c.stop("interface of embedded"); panic(1) })
	try("method value", func() { var c catcher = value{1}; f := c.stop; defer f("method value"); panic(1) })
	try("concrete method value", func() { f := value{1}.stop; defer f("concrete method value"); panic(1) })
	try("expression", func() { defer value.stop(value{1}, "expression"); panic(1) })
	try("expression in variable", func() { f := value.stop; defer f(value{1}, "expression in variable"); panic(1) })
	try("pointer expression", func() { defer (*direct).stop(&direct{1}, "pointer expression"); panic(1) })
	try("pointer to value expression", func() { defer (*value).stop(&value{1}, "pointer to value expression"); panic(1) })
	try("embedded", func() { defer outer{value{1}}.stop("embedded"); panic(1) })
	try("embedded pointer", func() { defer pointed{&value{1}}.stop("embedded pointer"); panic(1) })
	try("embedded twice", func() { defer deep{outer{value{1}}}.stop("embedded twice"); panic(1) })
	try("embedded interface", func() { defer held{value{1}}.stop("embedded interface"); panic(1) })
	try("embedded expression", func() { defer outer.stop(outer{value{1}}, "embedded expression"); panic(1) })
	try("embedded pointer method", func() { o := &outerDirect{}; defer o.stop("embedded pointer method"); panic(1) })
	try("plain", func() { defer value{1}.stop("plain"); panic(1) })
	try("interface expression", func() { defer catcher.stop(value{1}, "interface expression"); panic(1) })
}
