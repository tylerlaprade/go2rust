// A field selected through a defined pointer type, type link *node, is
// the pointed-to struct's field, read and written in place (Go's
// test/chan/powser2.go uses type PS *dch).
package main

import "fmt"

type node struct {
	val  int
	next *node
}

type link *node

func bump(l link) { l.val++ }

func main() {
	var l link = &node{val: 1}
	l.val = 5
	bump(l)
	fmt.Println(l.val, (*l).val)
	l.next = &node{val: 2}
	l.next.val *= 10
	fmt.Println(l.next.val, l.next.next == nil)
}
