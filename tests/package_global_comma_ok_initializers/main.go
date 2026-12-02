package main

import "fmt"

// A package variable pair set by a map index, a type assertion or a
// receive takes the value and the ok the expression has in that form, as
// v, ok = m[k] does in a function.

type T struct{ x int }

var ng int

func g() int {
	ng++
	return 4
}

var m = map[int]string{4: "four"}
var v, ok = m[g()]
var missing, found = m[5]
var t = &T{42}
var i interface{} = t
var tt, isT = i.(*T)
var s, isString = i.(string)
var _, alsoT = i.(*T)
var c = mk()
var got, open = <-c

func mk() chan int {
	ch := make(chan int, 1)
	ch <- 9
	return ch
}

func main() {
	fmt.Println(v, ok, ng, missing == "", found)
	fmt.Println(tt.x, isT, s == "", isString, alsoT, got, open)
}
