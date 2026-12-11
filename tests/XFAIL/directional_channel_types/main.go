// <-chan T and chan<- T are types of their own: %T, reflect, type
// switches, assertions and interface keys tell them from chan T.
package main

import (
	"fmt"
	"reflect"
)

type Events <-chan int

func producer() <-chan int {
	c := make(chan int, 1)
	c <- 1
	return c
}

func kind(x any) string {
	switch x.(type) {
	case chan int:
		return "bidirectional"
	case <-chan int:
		return "receive-only"
	case chan<- int:
		return "send-only"
	}
	return "other"
}

func main() {
	c := make(chan int, 1)
	var r <-chan int = c
	var s chan<- int = c
	fmt.Printf("%T %T %T %T\n", c, r, s, producer)
	fmt.Println(kind(c), kind(r), kind(s), kind(producer()))
	_, ok := any(r).(chan int)
	fmt.Println(ok, reflect.TypeOf(r).ChanDir(), reflect.TypeOf(s).ChanDir(), reflect.TypeOf(c).ChanDir())
	fmt.Println(reflect.TypeOf(r) == reflect.TypeOf(c), any(r) == any(c), any(r) == any((<-chan int)(c)))
	fmt.Println(r == c, c == r, s == c, r != nil)
	var named Events = c
	fmt.Printf("%T %v %v\n", named, named == r, reflect.TypeOf(named).ChanDir())
	m := map[any]string{c: "c", r: "r"}
	fmt.Println(len(m))
	s <- 5
	fmt.Println(<-r, <-producer())
}
