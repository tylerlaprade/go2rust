package main

import (
	"fmt"
	"reflect"
)

type bag struct{ F func() }

func plain() {}

func gen[T any]() func() { return func() { var t T; fmt.Println(t) } }

var pkg = func() int { return 7 }

func literals() {
	n := 3
	name("literal", func() { fmt.Println("x") })
	name("capturing", func() { fmt.Println(n) })
	name("empty", func() {})
	name("empty two", func() {})
	name("package", pkg)
	name("generic", gen[int]())
	name("generic function", gen[int])
	b := bag{plain}
	show("field", reflect.ValueOf(b).Field(0).Pointer())
	show("field literal", reflect.ValueOf(bag{func() { n++ }}).Field(0).Pointer())
	name("recovering", func() { recover() })
	fmt.Printf("%v\n", reflect.ValueOf(plain).Pointer() == reflect.ValueOf(b.F).Pointer())
}
