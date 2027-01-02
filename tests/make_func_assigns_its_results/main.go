package main

import (
	"fmt"
	"io"
	"os"
	"reflect"
)

type number int

func (n number) Read() int { return int(n) }

type list []int

type empty struct{}

type named chan int

type reader interface{ Read() int }

type wide interface {
	Read() int
	Write()
}

type both number

func (b both) Read() int { return int(b) }
func (b both) Write()    {}

func made[F any](v reflect.Value) F {
	t := reflect.TypeFor[F]()
	return reflect.MakeFunc(t, func([]reflect.Value) []reflect.Value { return []reflect.Value{v} }).Interface().(F)
}

func try(what string, f func()) {
	defer func() {
		if r := recover(); r != nil {
			fmt.Println(what, "panics:", r)
		}
	}()
	f()
}

func main() {
	fmt.Println(made[func() func() int](reflect.ValueOf(number(3)).Method(0))()())
	fmt.Printf("%T\n", made[func() any](reflect.ValueOf(number(3)).Method(0))())
	fmt.Printf("%T %v\n", made[func() list](reflect.ValueOf([]int{1, 2}))(), made[func() list](reflect.ValueOf([]int{1, 2}))())
	fmt.Printf("%T\n", made[func() []int](reflect.ValueOf(list{4}))())
	fmt.Println(made[func() reader](reflect.ValueOf(number(5)))().Read())
	var w wide = both(6)
	fmt.Println(made[func() reader](reflect.ValueOf(&w).Elem())().Read())
	w = nil
	fmt.Println(made[func() reader](reflect.ValueOf(&w).Elem())() == nil)
	fmt.Println(made[func() any](reflect.ValueOf(&w).Elem())() == nil)
	fmt.Println(made[func() error](reflect.ValueOf(io.EOF))())
	fmt.Println(made[func() empty](reflect.ValueOf("not empty"))())
	c := make(chan int, 1)
	made[func() <-chan int](reflect.ValueOf(c))()
	made[func() named](reflect.ValueOf(c))() <- 7
	fmt.Println(<-c)
	fmt.Println(made[func() *os.File](reflect.ValueOf(os.Stdin))() == os.Stdin)

	var held any = 8
	try("a wider interface", func() { made[func() reader](reflect.ValueOf(&held).Elem())() })
	try("another type", func() { made[func() string](reflect.ValueOf(number(9)))() })
	try("two names", func() { made[func() number](reflect.ValueOf(both(9)))() })
	try("no value", func() { made[func() int](reflect.Value{})() })
	try("a method", func() { made[func() func() string](reflect.ValueOf(number(3)).Method(0))() })
}
