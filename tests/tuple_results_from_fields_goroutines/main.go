package main

import "fmt"

// Functions that return a struct's slice, map or pointer field among
// several results, assigned to variables that already exist. Each variable
// gets the field's value: a slice header that shares the backing array, the
// same map, the same pointer. The field keeps its own.

type node struct {
	runes []rune
	attrs map[string]int
	next  *node
}

func leading(n *node) ([]rune, int) { return n.runes, len(n.runes) }

func table(n *node) (map[string]int, bool) { return n.attrs, n.attrs != nil }

func (n *node) parts() ([]rune, *node, error) { return n.runes, n.next, nil }

func main() {
	n := &node{runes: []rune("ab"), attrs: map[string]int{"a": 1}, next: &node{runes: []rune("next")}}

	var s []rune
	var size int
	for i := 0; i < 3; i++ {
		s, size = leading(n)
	}
	s[0] = 'x'
	fmt.Println(string(s), size, string(n.runes))

	var m map[string]int
	var ok bool
	m, ok = table(n)
	m["b"] = 2
	fmt.Println(len(m), ok, len(n.attrs), n.attrs["b"])

	var nx *node
	var err error
	done := make(chan bool)
	go func() {
		for i := 0; i < 2; i++ {
			s, nx, err = n.parts()
		}
		done <- true
	}()
	<-done
	nx.runes = []rune("changed")
	fmt.Println(string(s), string(n.next.runes), n.next == nx, err)
}
